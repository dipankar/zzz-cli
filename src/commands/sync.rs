use std::collections::HashSet;

use anyhow::Result;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::config::cli_config_dir;
use crate::db::connection::AnalyticsDb;
use crate::error::ZzzError;
use crate::models::manifest::{Manifest, PartitionEntry};
use crate::models::site::OutputFormat;
use crate::models::sync_state::{SyncState, SyncedPartition};
use crate::output;
use crate::storage::manifest::ManifestManager;
use crate::storage::s3::S3Store;

const TABLES: &[&str] = &[
    "request_logs",
    "engagement_events",
    "form_submissions",
    "sessions",
];

#[derive(Debug, Serialize)]
pub struct SyncSummary {
    pub site: String,
    pub site_id: String,
    pub remote_partitions: usize,
    pub downloaded_partitions: usize,
    /// Compacted files whose rows were already imported from their sources
    pub skipped_compacted: usize,
    pub rows_imported: u64,
    pub local_request_logs: u64,
    pub local_engagement_events: u64,
    pub local_form_submissions: u64,
    pub up_to_date: bool,
}

/// Decide which manifest partitions need downloading.
///
/// A partition is new if its key has not been synced. A compacted partition
/// whose source files were all synced already is recorded as synced without
/// downloading (its rows are already local). Returns (to_download,
/// already_covered).
pub fn plan_sync<'a>(
    manifest: &'a Manifest,
    synced: &HashSet<String>,
) -> (Vec<&'a PartitionEntry>, Vec<&'a PartitionEntry>) {
    let mut download = Vec::new();
    let mut covered = Vec::new();
    for p in &manifest.partitions {
        if synced.contains(&p.key) {
            continue;
        }
        if !p.sources.is_empty() && p.sources.iter().all(|s| synced.contains(s)) {
            covered.push(p);
        } else {
            download.push(p);
        }
    }
    (download, covered)
}

/// Sync analytics data from S3 to local DuckDB (incremental).
///
/// Every partition in the remote manifest that has not been imported yet is
/// downloaded, checksum-verified and inserted. Rows are de-duplicated by
/// their `id` primary key (`INSERT OR IGNORE`), so a partially synced
/// compacted file, an interrupted sync or a re-run never duplicates data.
///
/// Previous versions selected partitions by `date_end > last_synced_date`,
/// which silently skipped every flush later on the same day as the last
/// sync.
pub async fn run(site_alias: Option<&str>, format: OutputFormat, force: bool) -> Result<()> {
    let (alias, site) = super::resolve_site(site_alias)?;

    let site_id = site.site_id.as_deref().unwrap_or(&site.domain).to_string();
    let s3 = S3Store::new(&site.s3).await?;
    let manifest_mgr = ManifestManager::new(&s3);

    // 1. Load remote manifest
    let manifest = manifest_mgr.load(&site_id).await?;
    eprintln!(
        "Remote manifest: {} partitions, updated {}",
        manifest.partitions.len(),
        manifest.updated_at.format("%Y-%m-%d %H:%M:%S")
    );

    // 2. Load local sync state
    let data_dir = cli_config_dir().join("data").join(&alias);
    std::fs::create_dir_all(&data_dir)?;
    let state_path = data_dir.join("sync_state.json");

    let mut sync_state = if force {
        eprintln!("Force sync: resetting local state...");
        SyncState::default()
    } else {
        SyncState::load(&state_path)?
    };
    sync_state.site_id = site_id.clone();

    // 3. Open local DB
    let db_path = data_dir.join("analytics.duckdb");
    let db = AnalyticsDb::open(&db_path)?;

    if force {
        let conn = db.connection();
        let conn = conn
            .lock()
            .map_err(|e| anyhow::anyhow!("Lock error: {}", e))?;
        for table in &["request_logs", "engagement_events", "form_submissions"] {
            conn.execute_batch(&format!("DELETE FROM {}", table))?;
        }
        conn.execute_batch("CHECKPOINT;")?;
        eprintln!("Local DB truncated.");
    }

    // 4. Work out what is new
    let synced: HashSet<String> = sync_state.synced_partitions.keys().cloned().collect();
    let (to_download, covered) = plan_sync(&manifest, &synced);

    for entry in &covered {
        sync_state.synced_partitions.insert(
            entry.key.clone(),
            SyncedPartition {
                key: entry.key.clone(),
                checksum_sha256: entry.checksum_sha256.clone(),
                local_path: String::new(),
                row_count: entry.row_count,
            },
        );
    }

    if !to_download.is_empty() {
        eprintln!("{} new partition(s) to sync.", to_download.len());
    }

    // 5. Download and import each new partition
    let parquet_dir = data_dir.join("parquet");
    std::fs::create_dir_all(&parquet_dir)?;
    let mut total_rows = 0u64;

    for entry in &to_download {
        let table = extract_table_from_key(&entry.key)?;
        let local_name = entry.key.replace('/', "_");
        let local_path = parquet_dir.join(&local_name);

        eprintln!(
            "  Downloading {} ({} rows, {} bytes)...",
            entry.key, entry.row_count, entry.size_bytes
        );
        s3.download_file(&site_id, &entry.key, &local_path).await?;

        // Verify checksum
        let file_data = std::fs::read(&local_path)?;
        let checksum: String = Sha256::digest(&file_data)
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();
        if checksum != entry.checksum_sha256 {
            let _ = std::fs::remove_file(&local_path);
            return Err(ZzzError::Sync(format!(
                "Checksum mismatch for {}: expected {}, got {}",
                entry.key, entry.checksum_sha256, checksum
            ))
            .into());
        }

        // Import (idempotent: rows already present are ignored by id)
        let inserted = {
            let conn = db.connection();
            let conn = conn
                .lock()
                .map_err(|e| anyhow::anyhow!("Lock error: {}", e))?;
            let path = local_path.display().to_string().replace('\'', "''");
            conn.execute(
                &format!("INSERT OR IGNORE INTO {table} SELECT * FROM read_parquet('{path}')"),
                [],
            )?
        };
        total_rows += inserted as u64;

        sync_state.synced_partitions.insert(
            entry.key.clone(),
            SyncedPartition {
                key: entry.key.clone(),
                checksum_sha256: entry.checksum_sha256.clone(),
                local_path: local_path.to_string_lossy().to_string(),
                row_count: entry.row_count,
            },
        );
        if sync_state
            .last_synced_date
            .is_none_or(|d| entry.date_end > d)
        {
            sync_state.last_synced_date = Some(entry.date_end);
        }
        // Persist progress after every partition so an interrupted sync resumes.
        sync_state.save(&state_path)?;

        let _ = std::fs::remove_file(&local_path);
    }

    // 6. Checkpoint local DB and save state
    {
        let conn = db.connection();
        let conn = conn
            .lock()
            .map_err(|e| anyhow::anyhow!("Lock error: {}", e))?;
        conn.execute_batch("CHECKPOINT;")?;
    }
    sync_state.last_sync_at = Some(chrono::Utc::now());
    sync_state.save(&state_path)?;

    let stats = db.stats()?;
    let summary = SyncSummary {
        site: alias,
        site_id,
        remote_partitions: manifest.partitions.len(),
        downloaded_partitions: to_download.len(),
        skipped_compacted: covered.len(),
        rows_imported: total_rows,
        local_request_logs: stats.request_logs,
        local_engagement_events: stats.engagement_events,
        local_form_submissions: stats.form_submissions,
        up_to_date: to_download.is_empty(),
    };
    output::render(&summary, format)?;
    Ok(())
}

fn extract_table_from_key(key: &str) -> Result<&'static str> {
    // Keys look like "data/request_logs/request_logs_2026-04-06T10-15-00_ab12cd34.parquet".
    // Only known table names are accepted: the name is interpolated into SQL.
    let candidate = key.split('/').nth(1).unwrap_or("");
    if let Some(t) = TABLES.iter().find(|t| **t == candidate) {
        return Ok(t);
    }
    TABLES
        .iter()
        .find(|t| key.contains(*t))
        .copied()
        .ok_or_else(|| ZzzError::Sync(format!("Cannot determine table from key: {key}")).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, Utc};

    fn entry(key: &str, day: u32, sources: &[&str]) -> PartitionEntry {
        let d = NaiveDate::from_ymd_opt(2026, 1, day).unwrap();
        PartitionEntry {
            key: key.into(),
            table: "request_logs".into(),
            date_start: d,
            date_end: d,
            row_count: 1,
            size_bytes: 1,
            checksum_sha256: String::new(),
            created_at: Utc::now(),
            sources: sources.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn manifest(parts: Vec<PartitionEntry>) -> Manifest {
        let mut m = Manifest::new("s".into());
        m.partitions = parts;
        m
    }

    #[test]
    fn same_day_flushes_after_a_sync_are_picked_up() {
        // Regression: date-based selection skipped "b" because its date_end
        // equals the last synced date.
        let m = manifest(vec![entry("a", 5, &[]), entry("b", 5, &[])]);
        let synced: HashSet<String> = ["a".to_string()].into();
        let (dl, cov) = plan_sync(&m, &synced);
        assert_eq!(dl.iter().map(|p| p.key.as_str()).collect::<Vec<_>>(), ["b"]);
        assert!(cov.is_empty());
    }

    #[test]
    fn compacted_file_with_all_sources_synced_is_not_downloaded() {
        let m = manifest(vec![entry("c", 5, &["a", "b"])]);
        let synced: HashSet<String> = ["a".to_string(), "b".to_string()].into();
        let (dl, cov) = plan_sync(&m, &synced);
        assert!(dl.is_empty());
        assert_eq!(cov.len(), 1);
    }

    #[test]
    fn partially_synced_compacted_file_is_downloaded() {
        let m = manifest(vec![entry("c", 5, &["a", "b"])]);
        let synced: HashSet<String> = ["a".to_string()].into();
        let (dl, _) = plan_sync(&m, &synced);
        assert_eq!(dl.len(), 1);
    }

    #[test]
    fn table_from_key_rejects_unknown_tables() {
        assert_eq!(
            extract_table_from_key("data/request_logs/x.parquet").unwrap(),
            "request_logs"
        );
        assert!(extract_table_from_key("data/evil;DROP/x.parquet").is_err());
    }

    #[test]
    fn insert_or_ignore_deduplicates_by_id() {
        let dir = tempfile::tempdir().unwrap();
        let db = AnalyticsDb::open(dir.path().join("t.duckdb")).unwrap();
        let conn = db.connection();
        let conn = conn.lock().unwrap();
        conn.execute_batch(
            "INSERT INTO engagement_events VALUES \
             ('00000000-0000-0000-0000-000000000001','s','x','/','pageview','{}',now())",
        )
        .unwrap();
        let p = dir.path().join("e.parquet");
        conn.execute_batch(&format!(
            "COPY engagement_events TO '{}' (FORMAT PARQUET)",
            p.display()
        ))
        .unwrap();
        let n = conn
            .execute(
                &format!(
                    "INSERT OR IGNORE INTO engagement_events SELECT * FROM read_parquet('{}')",
                    p.display()
                ),
                [],
            )
            .unwrap();
        assert_eq!(n, 0);
    }
}
