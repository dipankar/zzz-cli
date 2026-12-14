use std::path::Path;
use std::sync::{Arc, Mutex};

use duckdb::Connection;

use super::analytics::AnalyticsRepository;
use super::schema::SCHEMA;
use crate::error::{Result, ZzzError};

/// DuckDB analytics database
pub struct AnalyticsDb {
    conn: Arc<Mutex<Connection>>,
}

impl AnalyticsDb {
    /// Open or create a DuckDB database at the given path
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Wrap an existing connection (for buffer mode)
    pub fn from_connection(conn: Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    /// Open a database for running analytics queries only.
    ///
    /// The database is locked down with [`lock_down`]: queries cannot read or
    /// write other files, attach databases or install/load extensions. Use
    /// [`AnalyticsDb::open`] for internal jobs that read Parquet files.
    pub fn open_for_queries<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(SCHEMA)?;
        lock_down(&conn, &[])?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Create a locked-down in-memory database (for testing)
    pub fn in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch(SCHEMA)?;
        lock_down(&conn, &[])?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Get analytics repository
    pub fn repository(&self) -> AnalyticsRepository {
        AnalyticsRepository::new(self.conn.clone())
    }

    /// Get raw connection (for lifecycle operations)
    pub fn connection(&self) -> Arc<Mutex<Connection>> {
        self.conn.clone()
    }

    /// Run compaction (checkpoint + vacuum)
    pub fn compact(&self) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute_batch("CHECKPOINT; VACUUM;")?;
        Ok(())
    }

    /// Get database statistics
    pub fn stats(&self) -> Result<DbStats> {
        let conn = self.lock_conn()?;

        let request_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM request_logs", [], |row| row.get(0))
            .unwrap_or(0);

        let event_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM engagement_events", [], |row| {
                row.get(0)
            })
            .unwrap_or(0);

        let form_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM form_submissions", [], |row| {
                row.get(0)
            })
            .unwrap_or(0);

        let session_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM sessions", [], |row| row.get(0))
            .unwrap_or(0);

        let site_count: i64 = conn
            .query_row(
                "SELECT COUNT(DISTINCT site_id) FROM request_logs",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        Ok(DbStats {
            request_logs: request_count as u64,
            engagement_events: event_count as u64,
            form_submissions: form_count as u64,
            sessions: session_count as u64,
            sites: site_count as u64,
        })
    }

    /// List distinct site_ids
    pub fn list_sites(&self) -> Result<Vec<String>> {
        let conn = self.lock_conn()?;
        let mut stmt =
            conn.prepare("SELECT DISTINCT site_id FROM request_logs ORDER BY site_id")?;
        let sites: Vec<String> = stmt
            .query_map([], |row| row.get(0))?
            .filter_map(|r| r.ok())
            .collect();
        Ok(sites)
    }

    fn lock_conn(&self) -> Result<std::sync::MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|e| ZzzError::Database(duckdb::Error::InvalidParameterName(e.to_string())))
    }
}

/// Extensions that analytics queries and the spool rely on. The bundled DuckDB
/// build does not link them in, so they are loaded before the lock: after it,
/// nothing can be installed or loaded.
const PRELOAD_EXTENSIONS: &[&str] = &["json", "icu", "parquet"];

/// Lock down a DuckDB database before it runs caller-supplied SQL.
///
/// The settings are global to the database instance, so they cover every
/// connection to it:
///
/// - `enable_external_access=false`: no file reads or writes (`read_text`,
///   `read_csv`, `COPY ... TO`), no `ATTACH`, no `INSTALL`/`LOAD`. Only the
///   database's own files and `allowed_dirs` stay reachable.
/// - `autoinstall_known_extensions` and `autoload_known_extensions` off.
/// - `lock_configuration=true`, so none of this can be undone with `SET`.
///
/// `allowed_dirs` is for internal jobs that must still write files from this
/// instance (the collector's Parquet spool).
pub fn lock_down(conn: &Connection, allowed_dirs: &[&Path]) -> Result<()> {
    for ext in PRELOAD_EXTENSIONS {
        if let Err(e) = conn.execute_batch(&format!("INSTALL {ext}; LOAD {ext};")) {
            tracing::warn!("DuckDB extension '{ext}' is unavailable: {e}");
        }
    }
    if !allowed_dirs.is_empty() {
        let list: Vec<String> = allowed_dirs
            .iter()
            .map(|d| format!("'{}'", d.display().to_string().replace('\'', "''")))
            .collect();
        conn.execute_batch(&format!("SET allowed_directories = [{}];", list.join(", ")))?;
    }
    conn.execute_batch(
        "SET autoinstall_known_extensions = false;
         SET autoload_known_extensions = false;
         SET enable_external_access = false;
         SET lock_configuration = true;",
    )?;
    Ok(())
}

/// Database statistics
#[derive(Debug, Clone, serde::Serialize)]
pub struct DbStats {
    pub request_logs: u64,
    pub engagement_events: u64,
    pub form_submissions: u64,
    pub sessions: u64,
    pub sites: u64,
}
