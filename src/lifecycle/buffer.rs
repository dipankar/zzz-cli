//! In-memory event buffer with a durable on-disk spool.
//!
//! Flushing happens in two steps:
//!
//! 1. **Spool**: under the buffer lock, each (site, table) slice is exported
//!    to a Parquet file in `<data_dir>/pending/` and removed from memory in
//!    one transaction. A small JSON sidecar describing the partition is
//!    written last (atomically via rename); a spool entry exists only once its
//!    sidecar exists.
//! 2. **Upload**: every spooled file is uploaded to S3 and added to the
//!    manifest; only then are the local files deleted.
//!
//! If S3 is unreachable the rows stay on local disk and are retried on the
//! next flush, on shutdown, and on the next start. Events are only lost if the
//! process is killed (SIGKILL/crash) before they reach the spool.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::{NaiveDate, Utc};
use duckdb::Connection;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::sync::Mutex as TokioMutex;

use crate::db::analytics::AnalyticsRepository;
use crate::db::connection::lock_down;
use crate::db::schema::SCHEMA;
use crate::error::{Result, ZzzError};
use crate::models::manifest::PartitionEntry;
use crate::storage::manifest::ManifestManager;
use crate::storage::s3::S3Store;

const TABLES: &[&str] = &["request_logs", "engagement_events", "form_submissions"];

/// Manages an in-memory DuckDB buffer that flushes to S3 as Parquet
pub struct BufferManager {
    buffer_conn: Arc<Mutex<Connection>>,
    s3: Arc<S3Store>,
    flush_lock: TokioMutex<()>,
    data_dir: PathBuf,
}

#[derive(Debug)]
pub struct FlushResult {
    pub site_id: String,
    pub table: String,
    pub parquet_key: String,
    pub rows_flushed: u64,
    pub size_bytes: u64,
}

/// Outcome of a flush: what reached S3, and what is still waiting on disk.
#[derive(Debug, Default)]
pub struct FlushReport {
    pub uploaded: Vec<FlushResult>,
    pub pending_files: usize,
    pub last_error: Option<String>,
}

/// Sidecar metadata for one spooled Parquet file.
#[derive(Debug, Serialize, Deserialize)]
struct PendingFlush {
    site_id: String,
    partition: PartitionEntry,
}

fn lock_err<T>(e: std::sync::PoisonError<T>) -> ZzzError {
    ZzzError::Lifecycle(format!("buffer lock poisoned: {e}"))
}

impl BufferManager {
    pub fn new(s3: Arc<S3Store>, data_dir: impl Into<PathBuf>) -> Result<Self> {
        let data_dir = data_dir.into();
        std::fs::create_dir_all(data_dir.join("pending"))?;
        // Absolute, so the spool paths match the allowed directory below.
        let data_dir = std::fs::canonicalize(&data_dir)?;
        let conn = Connection::open_in_memory()?;
        conn.execute_batch(SCHEMA)?;
        // The collector's SQL endpoints query this buffer, so it gets no
        // file access beyond the spool directory it exports Parquet to.
        lock_down(&conn, &[&data_dir.join("pending")])?;
        Ok(Self {
            buffer_conn: Arc::new(Mutex::new(conn)),
            s3,
            flush_lock: TokioMutex::new(()),
            data_dir,
        })
    }

    fn pending_dir(&self) -> PathBuf {
        self.data_dir.join("pending")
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
        let conn = self.buffer_conn.lock().map_err(lock_err)?;
        let mut total = 0u64;
        for table in TABLES {
            let count: i64 =
                conn.query_row(&format!("SELECT COUNT(*) FROM {}", table), [], |row| {
                    row.get(0)
                })?;
            total += count as u64;
        }
        Ok(total)
    }

    /// Number of spooled files waiting for upload.
    pub fn pending_count(&self) -> usize {
        self.pending_sidecars().map(|v| v.len()).unwrap_or(0)
    }

    /// Spool everything in memory to disk, then upload all spooled files.
    pub async fn flush_all(&self) -> Result<FlushReport> {
        let _guard = self.flush_lock.lock().await;
        self.spool_all()?;
        Ok(self.upload_pending_locked().await)
    }

    /// Retry uploading spooled files without touching the memory buffer.
    pub async fn upload_pending(&self) -> FlushReport {
        let _guard = self.flush_lock.lock().await;
        self.upload_pending_locked().await
    }

    /// Step 1: export every (site, table) slice to the spool directory.
    fn spool_all(&self) -> Result<()> {
        let conn = self.buffer_conn.lock().map_err(lock_err)?;
        let site_ids: Vec<String> = {
            let mut stmt = conn.prepare(
                "SELECT DISTINCT site_id FROM request_logs \
                 UNION SELECT DISTINCT site_id FROM engagement_events \
                 UNION SELECT DISTINCT site_id FROM form_submissions",
            )?;
            stmt.query_map([], |row| row.get(0))?
                .collect::<std::result::Result<_, _>>()?
        };
        for site_id in &site_ids {
            for table in TABLES {
                if let Err(e) = self.spool_table(&conn, site_id, table) {
                    // Rows stay in memory (the transaction rolled back) and
                    // are retried on the next flush.
                    tracing::error!("Spool error for {}/{}: {}", site_id, table, e);
                }
            }
        }
        Ok(())
    }

    fn spool_table(&self, conn: &Connection, site_id: &str, table: &str) -> Result<()> {
        let count: i64 = conn.query_row(
            &format!("SELECT COUNT(*) FROM {table} WHERE site_id = ?"),
            [site_id],
            |row| row.get(0),
        )?;
        if count == 0 {
            return Ok(());
        }

        let id = uuid::Uuid::new_v4().simple().to_string();
        let ts = Utc::now().format("%Y-%m-%dT%H-%M-%S");
        // Unique key: two flushes in the same second must not overwrite each other.
        let s3_key = format!("data/{table}/{table}_{ts}_{}.parquet", &id[..8]);
        let parquet_path = self.pending_dir().join(format!("{id}.parquet"));
        let sidecar_path = self.pending_dir().join(format!("{id}.json"));
        let escaped_site = site_id.replace('\'', "''");
        let escaped_path = parquet_path.display().to_string().replace('\'', "''");

        conn.execute_batch("BEGIN TRANSACTION")?;
        let exported = (|| -> Result<(Option<String>, Option<String>)> {
            let (min_d, max_d): (Option<String>, Option<String>) = conn.query_row(
                &format!(
                    // TIMESTAMPTZ -> DATE needs the ICU extension, which the
                    // bundled build lacks; the VARCHAR form starts with the
                    // UTC date ("2026-04-06 10:15:00+00").
                    "SELECT CAST(MIN(timestamp) AS VARCHAR), CAST(MAX(timestamp) AS VARCHAR) \
                     FROM {table} WHERE site_id = '{escaped_site}'"
                ),
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            conn.execute_batch(&format!(
                "COPY (SELECT * FROM {table} WHERE site_id = '{escaped_site}') \
                 TO '{escaped_path}' (FORMAT PARQUET)"
            ))?;
            conn.execute_batch(&format!(
                "DELETE FROM {table} WHERE site_id = '{escaped_site}'"
            ))?;
            Ok((min_d, max_d))
        })();
        let (min_d, max_d) = match exported {
            Ok(v) => v,
            Err(e) => {
                let _ = conn.execute_batch("ROLLBACK");
                let _ = std::fs::remove_file(&parquet_path);
                return Err(e);
            }
        };

        // Write the sidecar before committing the delete: if this fails, the
        // rows are restored by the rollback and nothing is lost.
        let today = Utc::now().date_naive();
        let parse = |d: Option<String>| {
            d.and_then(|s| NaiveDate::parse_from_str(s.get(..10)?, "%Y-%m-%d").ok())
                .unwrap_or(today)
        };
        let size = std::fs::metadata(&parquet_path)
            .map(|m| m.len())
            .unwrap_or(0);
        let sidecar = PendingFlush {
            site_id: site_id.to_string(),
            partition: PartitionEntry {
                key: s3_key,
                table: table.to_string(),
                date_start: parse(min_d),
                date_end: parse(max_d),
                row_count: count as u64,
                size_bytes: size,
                checksum_sha256: String::new(),
                created_at: Utc::now(),
                sources: Vec::new(),
            },
        };
        let written = compute_sha256(&parquet_path).and_then(|checksum| {
            let mut sidecar = sidecar;
            sidecar.partition.checksum_sha256 = checksum;
            write_atomic(&sidecar_path, &serde_json::to_vec_pretty(&sidecar)?)
        });
        if let Err(e) = written {
            let _ = conn.execute_batch("ROLLBACK");
            let _ = std::fs::remove_file(&parquet_path);
            let _ = std::fs::remove_file(&sidecar_path);
            return Err(e);
        }
        if let Err(e) = conn.execute_batch("COMMIT") {
            // Rows are back in memory; drop the spool entry to avoid duplicates.
            let _ = std::fs::remove_file(&sidecar_path);
            let _ = std::fs::remove_file(&parquet_path);
            return Err(e.into());
        }
        Ok(())
    }

    fn pending_sidecars(&self) -> Result<Vec<PathBuf>> {
        let mut out: Vec<PathBuf> = std::fs::read_dir(self.pending_dir())?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        out.sort();
        Ok(out)
    }

    /// Step 2: upload spooled files. Stops at the first failure (S3 is
    /// probably down; the SDK has already retried with backoff) and leaves
    /// the rest on disk for the next attempt.
    async fn upload_pending_locked(&self) -> FlushReport {
        let mut report = FlushReport::default();
        let sidecars = match self.pending_sidecars() {
            Ok(s) => s,
            Err(e) => {
                report.last_error = Some(format!("cannot read spool dir: {e}"));
                return report;
            }
        };
        for (i, sidecar_path) in sidecars.iter().enumerate() {
            match self.upload_one(sidecar_path).await {
                Ok(r) => report.uploaded.push(r),
                Err(e) => {
                    tracing::error!("Upload of {} failed: {}", sidecar_path.display(), e);
                    report.last_error = Some(e.to_string());
                    report.pending_files = sidecars.len() - i;
                    return report;
                }
            }
        }
        report
    }

    async fn upload_one(&self, sidecar_path: &Path) -> Result<FlushResult> {
        let meta: PendingFlush = serde_json::from_slice(&std::fs::read(sidecar_path)?)?;
        let parquet_path = sidecar_path.with_extension("parquet");
        let entry = meta.partition;
        if !parquet_path.exists() {
            // Interrupted cleanup after a successful upload; nothing to send.
            tracing::warn!(
                "Dropping spool entry {} without parquet file",
                sidecar_path.display()
            );
            std::fs::remove_file(sidecar_path)?;
            return Ok(FlushResult {
                site_id: meta.site_id,
                table: entry.table,
                parquet_key: entry.key,
                rows_flushed: 0,
                size_bytes: 0,
            });
        }

        self.s3
            .upload_file(&meta.site_id, &entry.key, &parquet_path)
            .await?;
        ManifestManager::new(&self.s3)
            .update(&meta.site_id, |m| m.add_partition(entry.clone()))
            .await?;

        // Delete the parquet first: a sidecar without its parquet is
        // detected and dropped; a parquet without sidecar is just garbage.
        let _ = std::fs::remove_file(&parquet_path);
        std::fs::remove_file(sidecar_path)?;

        Ok(FlushResult {
            site_id: meta.site_id,
            table: entry.table,
            parquet_key: entry.key,
            rows_flushed: entry.row_count,
            size_bytes: entry.size_bytes,
        })
    }
}

fn write_atomic(path: &Path, data: &[u8]) -> Result<()> {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

fn compute_sha256(path: &Path) -> Result<String> {
    let data = std::fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update(&data);
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::S3Config;
    use crate::models::analytics::{EngagementEvent, EngagementType};

    /// An S3 store pointing at a closed local port: every request fails fast
    /// with a connection error.
    async fn unreachable_s3() -> Arc<S3Store> {
        let cfg = S3Config {
            endpoint: "http://127.0.0.1:9".into(),
            bucket: "test-bucket".into(),
            access_key_id: Some("test".into()),
            secret_access_key: Some("test".into()),
            ..S3Config::default()
        };
        Arc::new(S3Store::new(&cfg).await.unwrap())
    }

    fn event(site: &str) -> EngagementEvent {
        EngagementEvent {
            id: uuid::Uuid::new_v4(),
            site_id: site.into(),
            session_id: "s1".into(),
            page_path: "/".into(),
            event_type: EngagementType::PageView,
            event_data: serde_json::json!({}),
            timestamp: Utc::now(),
        }
    }

    #[tokio::test]
    async fn s3_failure_keeps_rows_in_spool_and_retries() {
        let dir = tempfile::tempdir().unwrap();
        let buf = BufferManager::new(unreachable_s3().await, dir.path()).unwrap();
        let repo = buf.repository();
        repo.record_event(&event("a.example")).unwrap();
        repo.record_event(&event("a.example")).unwrap();
        repo.record_event(&event("b.example")).unwrap();

        let report = buf.flush_all().await.unwrap();
        assert!(report.uploaded.is_empty());
        assert!(report.last_error.is_some());
        // Memory buffer drained into the durable spool: one file per site.
        assert_eq!(buf.row_count().unwrap(), 0);
        assert_eq!(buf.pending_count(), 2);

        // Sidecars describe the rows they hold.
        let mut rows = 0;
        for p in buf.pending_sidecars().unwrap() {
            let meta: PendingFlush = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
            assert!(p.with_extension("parquet").exists());
            assert_eq!(meta.partition.table, "engagement_events");
            assert_eq!(meta.partition.checksum_sha256.len(), 64);
            rows += meta.partition.row_count;
        }
        assert_eq!(rows, 3);

        // A retry still fails but loses nothing.
        let again = buf.upload_pending().await;
        assert!(again.uploaded.is_empty());
        assert_eq!(buf.pending_count(), 2);

        // A new BufferManager on the same dir (i.e. after a restart) sees them.
        let buf2 = BufferManager::new(unreachable_s3().await, dir.path()).unwrap();
        assert_eq!(buf2.pending_count(), 2);
    }

    #[tokio::test]
    async fn spooled_parquet_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let buf = BufferManager::new(unreachable_s3().await, dir.path()).unwrap();
        buf.repository().record_event(&event("it's.odd")).unwrap();
        buf.repository().record_event(&event("a.example")).unwrap();
        let _ = buf.flush_all().await.unwrap();
        let conn = Connection::open_in_memory().unwrap();
        let mut total = 0i64;
        for p in buf.pending_sidecars().unwrap() {
            let path = p.with_extension("parquet");
            let n: i64 = conn
                .query_row(
                    &format!("SELECT COUNT(*) FROM read_parquet('{}')", path.display()),
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            total += n;
        }
        assert_eq!(total, 2);
    }

    #[tokio::test]
    async fn buffer_queries_cannot_touch_files() {
        let dir = tempfile::tempdir().unwrap();
        let buf = BufferManager::new(unreachable_s3().await, dir.path()).unwrap();
        let repo = buf.repository();
        repo.record_event(&event("a.example")).unwrap();

        assert!(
            repo.query("SELECT * FROM read_text('/etc/passwd')", 10)
                .is_err()
        );
        let outside = dir.path().join("outside.csv");
        let sql = format!("SELECT * FROM read_csv('{}')", outside.display());
        std::fs::write(&outside, "a\n1\n").unwrap();
        assert!(repo.query(&sql, 10).is_err());
        // The spool still works under the lock.
        let _ = buf.flush_all().await.unwrap();
        assert_eq!(buf.pending_count(), 1);
    }
}
#[cfg(test)]
mod spool_tests {
    use super::*;
    #[tokio::test]
    async fn spool_records_utc_date_range() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = crate::config::S3Config {
            endpoint: "http://127.0.0.1:9".into(),
            bucket: "b".into(),
            access_key_id: Some("t".into()),
            secret_access_key: Some("t".into()),
            ..Default::default()
        };
        let buf =
            BufferManager::new(Arc::new(S3Store::new(&cfg).await.unwrap()), dir.path()).unwrap();
        buf.repository()
            .record_event(&crate::models::analytics::EngagementEvent {
                id: uuid::Uuid::new_v4(),
                site_id: "a".into(),
                session_id: "s".into(),
                page_path: "/".into(),
                event_type: crate::models::analytics::EngagementType::PageView,
                event_data: serde_json::json!({}),
                timestamp: Utc::now(),
            })
            .unwrap();
        let conn = buf.buffer_conn.lock().unwrap();
        buf.spool_table(&conn, "a", "engagement_events").unwrap();
        let p = buf.pending_sidecars().unwrap();
        let meta: PendingFlush = serde_json::from_slice(&std::fs::read(&p[0]).unwrap()).unwrap();
        assert_eq!(meta.partition.date_start, Utc::now().date_naive());
    }
}
