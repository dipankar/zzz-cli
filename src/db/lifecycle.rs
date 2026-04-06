use std::path::Path;
use std::sync::{Arc, Mutex};

use duckdb::Connection;

use crate::error::{Result, ZzzError};
use crate::models::lifecycle::*;

/// Data lifecycle manager for compaction, splitting, and archival
pub struct LifecycleManager {
    conn: Arc<Mutex<Connection>>,
    data_dir: String,
}

impl LifecycleManager {
    pub fn new(conn: Arc<Mutex<Connection>>, data_dir: String) -> Self {
        Self { conn, data_dir }
    }

    /// Get lifecycle status for a site
    pub fn status(&self, site_id: Option<&str>) -> Result<LifecycleStatus> {
        let conn = self.lock_conn()?;
        let site_filter = site_id
            .map(|s| format!("WHERE site_id = '{}'", s.replace('\'', "''")))
            .unwrap_or_default();

        // Get active data stats
        let sql = format!(
            "SELECT MIN(timestamp)::DATE, MAX(timestamp)::DATE, COUNT(*) FROM request_logs {}",
            site_filter
        );
        let (start, end, count): (Option<String>, Option<String>, i64) = conn
            .query_row(&sql, [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap_or((None, None, 0));

        // Get partitions
        let partition_filter = site_id
            .map(|s| format!("WHERE site_id = '{}'", s.replace('\'', "''")))
            .unwrap_or_default();
        let sql = format!(
            "SELECT partition_id, site_id, start_date, end_date, row_count, size_bytes, status, archived_at, archive_path, created_at FROM data_partitions {} ORDER BY start_date",
            partition_filter
        );
        let mut stmt = conn.prepare(&sql)?;
        let partitions: Vec<DataPartition> = stmt
            .query_map([], |row| {
                Ok(DataPartition {
                    partition_id: row.get(0)?,
                    site_id: row.get(1)?,
                    start_date: row.get::<_, String>(2)?
                        .parse()
                        .unwrap_or_default(),
                    end_date: row.get::<_, String>(3)?
                        .parse()
                        .unwrap_or_default(),
                    row_count: row.get::<_, i64>(4).unwrap_or(0) as u64,
                    size_bytes: row.get::<_, i64>(5).unwrap_or(0) as u64,
                    status: match row.get::<_, String>(6)?.as_str() {
                        "archived" => PartitionStatus::Archived,
                        "deleted" => PartitionStatus::Deleted,
                        _ => PartitionStatus::Active,
                    },
                    archived_at: None, // TODO: parse
                    archive_path: row.get(8)?,
                    created_at: chrono::Utc::now(), // TODO: parse
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        // Calculate local storage size
        let db_path = Path::new(&self.data_dir).join("analytics.duckdb");
        let current_size = std::fs::metadata(&db_path)
            .map(|m| m.len())
            .unwrap_or(0);

        Ok(LifecycleStatus {
            site_id: site_id.unwrap_or("all").to_string(),
            active_period_start: start.and_then(|s| s.parse().ok()),
            active_period_end: end.and_then(|s| s.parse().ok()),
            active_row_count: count as u64,
            active_size_bytes: current_size,
            partitions,
            max_local_storage_bytes: 10 * 1024 * 1024 * 1024, // 10 GB default
            current_local_storage_bytes: current_size,
        })
    }

    /// Compact the database (checkpoint + vacuum)
    pub fn compact(&self) -> Result<CompactionResult> {
        let start = std::time::Instant::now();
        let conn = self.lock_conn()?;

        let rows_before: i64 = conn
            .query_row("SELECT COUNT(*) FROM request_logs", [], |row| row.get(0))
            .unwrap_or(0);

        conn.execute_batch("CHECKPOINT; VACUUM;")?;

        let rows_after: i64 = conn
            .query_row("SELECT COUNT(*) FROM request_logs", [], |row| row.get(0))
            .unwrap_or(0);

        Ok(CompactionResult {
            rows_before: rows_before as u64,
            rows_after: rows_after as u64,
            size_before_bytes: 0, // TODO: measure before
            size_after_bytes: 0,  // TODO: measure after
            duration_ms: start.elapsed().as_millis() as u64,
        })
    }

    /// Split old data into a separate partition file
    pub fn split(&self, _before_days: u32) -> Result<Option<DataPartition>> {
        // TODO: Implement data splitting
        // 1. Query data older than before_days
        // 2. Export to new DuckDB file in data/archive/
        // 3. Delete from active DB
        // 4. Register in data_partitions table
        tracing::info!("Data splitting not yet implemented");
        Ok(None)
    }

    fn lock_conn(&self) -> Result<std::sync::MutexGuard<'_, Connection>> {
        self.conn.lock().map_err(|e| {
            ZzzError::Database(duckdb::Error::InvalidParameterName(e.to_string()))
        })
    }
}
