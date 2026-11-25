use std::sync::{Arc, Mutex};

use chrono::Utc;
use duckdb::Connection;
use sha2::{Digest, Sha256};
use tokio::sync::Mutex as TokioMutex;

use crate::db::analytics::AnalyticsRepository;
use crate::db::schema::SCHEMA;
use crate::error::{Result, ZzzError};
use crate::models::manifest::PartitionEntry;
use crate::storage::manifest::ManifestManager;
use crate::storage::s3::S3Store;

const TABLES: &[&str] = &[
    "request_logs",
    "engagement_events",
    "form_submissions",
];

/// Manages an in-memory DuckDB buffer that flushes to S3 as Parquet
pub struct BufferManager {
    buffer_conn: Arc<Mutex<Connection>>,
    s3: Arc<S3Store>,
    flush_lock: TokioMutex<()>,
    data_dir: String,
}

pub struct FlushResult {
    pub site_id: String,
    pub table: String,
    pub parquet_key: String,
    pub rows_flushed: u64,
    pub size_bytes: u64,
}

impl BufferManager {
    pub fn new(s3: Arc<S3Store>, data_dir: String) -> Result<Self> {
        let conn = Connection::open_in_memory()
            .map_err(|e| ZzzError::Database(e))?;
        conn.execute_batch(SCHEMA)
            .map_err(|e| ZzzError::Database(e))?;
        Ok(Self {
            buffer_conn: Arc::new(Mutex::new(conn)),
            s3,
            flush_lock: TokioMutex::new(()),
            data_dir,
        })
    }

    /// Get the buffer connection for writes
    pub fn connection(&self) -> Arc<Mutex<Connection>> {
        self.buffer_conn.clone()
    }

    /// Get a repository for the buffer
    pub fn repository(&self) -> AnalyticsRepository {
        AnalyticsRepository::new(self.buffer_conn.clone())
    }

    /// Count total rows across all tables in the buffer
    pub fn row_count(&self) -> Result<u64> {
        let conn = self.buffer_conn.lock().map_err(|e| {
            ZzzError::Database(duckdb::Error::InvalidParameterName(e.to_string()))
        })?;
        let mut total = 0u64;
        for table in TABLES {
            let count: i64 = conn
                .query_row(&format!("SELECT COUNT(*) FROM {}", table), [], |row| row.get(0))
                .unwrap_or(0);
            total += count as u64;
        }
        Ok(total)
    }

    /// Flush all data in the buffer to S3 as Parquet files
    pub async fn flush_all(&self) -> Result<Vec<FlushResult>> {
        let _guard = self.flush_lock.lock().await;
        let mut results = Vec::new();

        // Get distinct site_ids from request_logs
        let site_ids = {
            let conn = self.buffer_conn.lock().map_err(|e| {
                ZzzError::Database(duckdb::Error::InvalidParameterName(e.to_string()))
            })?;
            let mut stmt = conn.prepare(
                "SELECT DISTINCT site_id FROM request_logs \
                 UNION SELECT DISTINCT site_id FROM engagement_events \
                 UNION SELECT DISTINCT site_id FROM form_submissions",
            )?;
            let ids: Vec<String> = stmt
                .query_map([], |row| row.get(0))?
                .filter_map(|r| r.ok())
                .collect();
            ids
        };

        for site_id in &site_ids {
            for table in TABLES {
                match self.flush_table(site_id, table).await {
                    Ok(Some(result)) => results.push(result),
                    Ok(None) => {} // no rows for this table/site
                    Err(e) => {
                        tracing::error!("Flush error for {}/{}: {}", site_id, table, e);
                    }
                }
            }
        }

        Ok(results)
    }

    async fn flush_table(&self, site_id: &str, table: &str) -> Result<Option<FlushResult>> {
        let tmp_dir = std::path::PathBuf::from(&self.data_dir);
        std::fs::create_dir_all(&tmp_dir)?;

        let ts = Utc::now().format("%Y-%m-%dT%H-%M-%S").to_string();
        let parquet_filename = format!("{}_{}.parquet", table, ts);
        let tmp_path = tmp_dir.join(&parquet_filename);
        let s3_key = format!("data/{}/{}", table, parquet_filename);

        let (row_count, file_size) = {
            let conn = self.buffer_conn.lock().map_err(|e| {
                ZzzError::Database(duckdb::Error::InvalidParameterName(e.to_string()))
            })?;

            // Count rows
            let escaped_site = site_id.replace('\'', "''");
            let count: i64 = conn
                .query_row(
                    &format!(
                        "SELECT COUNT(*) FROM {} WHERE site_id = '{}'",
                        table, escaped_site
                    ),
                    [],
                    |row| row.get(0),
                )
                .unwrap_or(0);

            if count == 0 {
                return Ok(None);
            }

            // Export to Parquet
            conn.execute_batch(&format!(
                "COPY (SELECT * FROM {} WHERE site_id = '{}') TO '{}' (FORMAT PARQUET)",
                table,
                escaped_site,
                tmp_path.display()
            ))?;

            // Delete flushed rows
            conn.execute_batch(&format!(
                "DELETE FROM {} WHERE site_id = '{}'",
                table, escaped_site
            ))?;

            let size = std::fs::metadata(&tmp_path)
                .map(|m| m.len())
                .unwrap_or(0);

            (count as u64, size)
        };

        // Compute checksum
        let checksum = compute_sha256(&tmp_path)?;

        // Upload to S3
        self.s3.upload_file(site_id, &s3_key, &tmp_path).await?;

        // Update manifest
        let manifest_mgr = ManifestManager::new(&self.s3);
        let mut manifest = manifest_mgr.load(site_id).await?;
        manifest.add_partition(PartitionEntry {
            key: s3_key.clone(),
            table: table.to_string(),
            date_start: Utc::now().date_naive(),
            date_end: Utc::now().date_naive(),
            row_count,
            size_bytes: file_size,
            checksum_sha256: checksum,
            created_at: Utc::now(),
        });
        manifest_mgr.save(&manifest).await?;

        // Clean up temp file
        let _ = std::fs::remove_file(&tmp_path);

        Ok(Some(FlushResult {
            site_id: site_id.to_string(),
            table: table.to_string(),
            parquet_key: s3_key,
            rows_flushed: row_count,
            size_bytes: file_size,
        }))
    }
}

fn compute_sha256(path: &std::path::Path) -> Result<String> {
    let data = std::fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update(&data);
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect())
}
