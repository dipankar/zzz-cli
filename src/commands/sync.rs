use anyhow::Result;
use sha2::{Digest, Sha256};

use crate::config::{cli_config_dir, load_cli_config};
use crate::db::connection::AnalyticsDb;
use crate::models::site::OutputFormat;
use crate::models::sync_state::{SyncState, SyncedPartition};
use crate::storage::manifest::ManifestManager;
use crate::storage::s3::S3Store;

/// Sync analytics data from S3 to local DuckDB (incremental, date-based)
///
/// Only downloads partitions with date_end > last_synced_date.
/// Appends to local DB — never truncates already-synced data.
/// Compaction on S3 is invisible to already-synced data.
pub async fn run(site_alias: Option<&str>, _format: OutputFormat, force: bool) -> Result<()> {
    let config = load_cli_config()?;
    let alias = site_alias
        .map(|s| s.to_string())
        .or(config.settings.default_site.clone())
        .ok_or_else(|| anyhow::anyhow!("No site specified"))?;
    let site = config
        .sites
        .get(&alias)
        .ok_or_else(|| anyhow::anyhow!("Site '{}' not found", alias))?;

    let site_id = site.site_id.as_deref().unwrap_or(&site.domain);
    let s3 = S3Store::new(&site.s3).await?;
    let manifest_mgr = ManifestManager::new(&s3);

    // 1. Load remote manifest
    let manifest = manifest_mgr.load(site_id).await?;
    println!(
        "Remote manifest: {} partitions, updated {}",
        manifest.partitions.len(),
        manifest.updated_at.format("%Y-%m-%d %H:%M:%S")
    );

    // 2. Load local sync state
    let data_dir = cli_config_dir().join("data").join(&alias);
    std::fs::create_dir_all(&data_dir)?;
    let state_path = data_dir.join("sync_state.json");

    let mut sync_state = if force {
        println!("Force sync: resetting local state...");
        SyncState {
            site_id: site_id.to_string(),
            ..Default::default()
        }
    } else {
        SyncState::load(&state_path)?
    };
    sync_state.site_id = site_id.to_string();

    // 3. Open local DB
    let db_path = data_dir.join("analytics.duckdb");
    let db = AnalyticsDb::open(&db_path)?;

    // If force, truncate local tables
    if force {
        let conn = db.connection();
        let conn = conn.lock().map_err(|e| anyhow::anyhow!("Lock error: {}", e))?;
        for table in &["request_logs", "engagement_events", "form_submissions"] {
            conn.execute_batch(&format!("DELETE FROM {}", table))?;
        }
        conn.execute_batch("CHECKPOINT;")?;
        println!("Local DB truncated.");
    }

    // 4. Filter partitions: only fetch data AFTER last_synced_date
    let last_date = sync_state.last_synced_date;
    let new_partitions: Vec<_> = manifest
        .partitions
        .iter()
        .filter(|p| match last_date {
            Some(d) => p.date_end > d,
            None => true, // first sync: download everything
        })
        .collect();

    if new_partitions.is_empty() {
        println!("Already up to date (last synced: {}).",
            last_date.map(|d| d.to_string()).unwrap_or_else(|| "never".to_string()));
        return Ok(());
    }

    println!(
        "{} new partition(s) to sync (after {}).",
        new_partitions.len(),
        last_date.map(|d| d.to_string()).unwrap_or_else(|| "start".to_string()),
    );

    // 5. Download and import each new partition
    let parquet_dir = data_dir.join("parquet");
    std::fs::create_dir_all(&parquet_dir)?;
    let mut max_date = last_date;
    let mut total_rows = 0u64;

    for entry in &new_partitions {
        let local_name = entry.key.replace('/', "_");
        let local_path = parquet_dir.join(&local_name);

        println!(
            "  Downloading {} ({} rows, {} bytes)...",
            entry.key, entry.row_count, entry.size_bytes
        );
        s3.download_file(site_id, &entry.key, &local_path).await?;

        // Verify checksum
        let file_data = std::fs::read(&local_path)?;
        let mut hasher = Sha256::new();
        hasher.update(&file_data);
        let checksum: String = hasher.finalize().iter().map(|b| format!("{:02x}", b)).collect();
        if checksum != entry.checksum_sha256 {
            anyhow::bail!(
                "Checksum mismatch for {}: expected {}, got {}",
                entry.key, entry.checksum_sha256, checksum
            );
        }

        // Import into local DuckDB (append, not truncate)
        let table = extract_table_from_key(&entry.key)?;
        let conn = db.connection();
        let conn = conn.lock().map_err(|e| anyhow::anyhow!("Lock error: {}", e))?;
        conn.execute_batch(&format!(
            "INSERT INTO {} SELECT * FROM read_parquet('{}')",
            table,
            local_path.display()
        ))?;

        total_rows += entry.row_count;

        // Track this partition
        sync_state.synced_partitions.insert(
            entry.key.clone(),
            SyncedPartition {
                key: entry.key.clone(),
                checksum_sha256: entry.checksum_sha256.clone(),
                local_path: local_path.to_string_lossy().to_string(),
                row_count: entry.row_count,
            },
        );

        // Update max synced date
        if max_date.map_or(true, |d| entry.date_end > d) {
            max_date = Some(entry.date_end);
        }

        // Clean up downloaded Parquet (data is now in DuckDB)
        let _ = std::fs::remove_file(&local_path);
    }

    // 6. Checkpoint local DB
    {
        let conn = db.connection();
        let conn = conn.lock().map_err(|e| anyhow::anyhow!("Lock error: {}", e))?;
        conn.execute_batch("CHECKPOINT;")?;
    }

    // 7. Update sync state
    sync_state.last_synced_date = max_date;
    sync_state.last_sync_at = Some(chrono::Utc::now());
    sync_state.save(&state_path)?;

    let stats = db.stats()?;
    println!(
        "Sync complete. Imported {} rows. Local DB: {} request_logs, {} events, {} forms. Synced through {}.",
        total_rows,
        stats.request_logs,
        stats.engagement_events,
        stats.form_submissions,
        max_date.map(|d| d.to_string()).unwrap_or_else(|| "unknown".to_string()),
    );

    Ok(())
}

fn extract_table_from_key(key: &str) -> Result<&str> {
    // Keys look like "data/request_logs/2026-04-06T10-15-00.parquet"
    let parts: Vec<&str> = key.split('/').collect();
    if parts.len() >= 2 {
        Ok(parts[1])
    } else {
        for table in &["request_logs", "engagement_events", "form_submissions", "sessions"] {
            if key.contains(table) {
                return Ok(table);
            }
        }
        anyhow::bail!("Cannot determine table from key: {}", key)
    }
}
