use std::collections::HashMap;
use std::sync::Arc;

use chrono::{Datelike, NaiveDate, Utc};
use sha2::{Digest, Sha256};

use crate::db::schema::SCHEMA;
use crate::error::{Result, ZzzError};
use crate::models::manifest::PartitionEntry;
use crate::storage::manifest::ManifestManager;
use crate::storage::s3::S3Store;

const TABLES: &[&str] = &["request_logs", "engagement_events", "form_submissions"];

/// Compacts small Parquet files into larger ones on S3
pub struct Compactor {
    s3: Arc<S3Store>,
    data_dir: String,
    /// Min files per group before triggering per-day compaction
    threshold: u32,
    /// Days after which daily files get merged into monthly files
    monthly_after_days: u32,
}

pub struct CompactionReport {
    pub site_id: String,
    pub daily_compactions: u32,
    pub monthly_compactions: u32,
    pub files_before: usize,
    pub files_after: usize,
}

impl Compactor {
    pub fn new(s3: Arc<S3Store>, data_dir: String, threshold: u32) -> Self {
        Self {
            s3,
            data_dir,
            threshold,
            monthly_after_days: 30,
        }
    }

    /// Discover site_ids by listing top-level S3 prefixes that have manifests
    pub async fn discover_sites(&self) -> Result<Vec<String>> {
        // List all objects under the prefix, look for manifest.json files
        // (list_objects("", "") would list "<prefix>/" and find nothing)
        let objects = self.s3.list_all().await?;
        let mut sites = Vec::new();
        for obj in &objects {
            // Keys look like "v1/example.com/manifest.json" — after prefix stripping
            // they look like "example.com/manifest.json"
            if obj.key.ends_with("/manifest.json") {
                if let Some(site_id) = obj.key.strip_suffix("/manifest.json") {
                    if !site_id.contains('/') {
                        sites.push(site_id.to_string());
                    }
                }
            }
        }
        Ok(sites)
    }

    /// Compact all tables for a site: per-day first, then monthly for old data
    pub async fn compact_site(&self, site_id: &str) -> Result<CompactionReport> {
        let manifest_mgr = ManifestManager::new(&self.s3);
        let manifest = manifest_mgr.load(site_id).await?;
        let files_before = manifest.partitions.len();
        let mut daily_compactions = 0u32;
        let mut monthly_compactions = 0u32;

        // Phase 1: Per-day compaction (merge intra-day flush files)
        for table in TABLES {
            let parts = manifest.partitions_for_table(table);
            let mut by_day: HashMap<NaiveDate, Vec<&PartitionEntry>> = HashMap::new();
            for p in &parts {
                by_day.entry(p.date_start).or_default().push(p);
            }

            for (date, day_parts) in &by_day {
                if day_parts.len() < self.threshold as usize {
                    continue;
                }
                tracing::info!(
                    "Daily compaction: {}/{} — {} files for {}",
                    site_id,
                    table,
                    day_parts.len(),
                    date
                );
                match self.compact_partitions(site_id, table, day_parts).await {
                    Ok(_) => daily_compactions += 1,
                    Err(e) => tracing::error!(
                        "Daily compaction failed: {}/{}/{}: {}",
                        site_id,
                        table,
                        date,
                        e
                    ),
                }
            }
        }

        // Phase 2: Monthly compaction (merge old daily files into monthly files)
        let cutoff =
            Utc::now().date_naive() - chrono::Duration::days(self.monthly_after_days as i64);
        let manifest = manifest_mgr.load(site_id).await?; // reload after daily compaction

        for table in TABLES {
            let parts = manifest.partitions_for_table(table);

            // Group old partitions by year-month
            let mut by_month: HashMap<(i32, u32), Vec<&PartitionEntry>> = HashMap::new();
            for p in &parts {
                if p.date_end <= cutoff {
                    let key = (p.date_start.year(), p.date_start.month());
                    by_month.entry(key).or_default().push(p);
                }
            }

            for ((year, month), month_parts) in &by_month {
                if month_parts.len() < 2 {
                    continue; // already a single file for this month
                }
                tracing::info!(
                    "Monthly compaction: {}/{} — {} files for {}-{:02}",
                    site_id,
                    table,
                    month_parts.len(),
                    year,
                    month
                );
                match self.compact_partitions(site_id, table, month_parts).await {
                    Ok(_) => monthly_compactions += 1,
                    Err(e) => tracing::error!(
                        "Monthly compaction failed: {}/{}/{}-{:02}: {}",
                        site_id,
                        table,
                        year,
                        month,
                        e
                    ),
                }
            }
        }

        let manifest = manifest_mgr.load(site_id).await?;
        let files_after = manifest.partitions.len();

        Ok(CompactionReport {
            site_id: site_id.to_string(),
            daily_compactions,
            monthly_compactions,
            files_before,
            files_after,
        })
    }

    /// Merge a set of partition entries into a single compacted Parquet file
    async fn compact_partitions(
        &self,
        site_id: &str,
        table: &str,
        parts: &[&PartitionEntry],
    ) -> Result<()> {
        if parts.is_empty() {
            return Ok(());
        }

        let tmp_dir = tempfile::tempdir()?;

        // 1. Download all Parquet files
        for part in parts {
            let local_name = part.key.replace('/', "_");
            let local_path = tmp_dir.path().join(&local_name);
            self.s3
                .download_file(site_id, &part.key, &local_path)
                .await?;
        }

        // 2. Merge in temp DuckDB
        let conn = duckdb::Connection::open_in_memory().map_err(ZzzError::Database)?;
        conn.execute_batch(SCHEMA).map_err(ZzzError::Database)?;

        for part in parts {
            let local_name = part.key.replace('/', "_");
            let local_path = tmp_dir.path().join(&local_name);
            conn.execute_batch(&format!(
                "INSERT INTO {} SELECT * FROM read_parquet('{}')",
                table,
                local_path.display()
            ))
            .map_err(ZzzError::Database)?;
        }

        // 3. Export compacted Parquet
        let compacted_path = tmp_dir.path().join("compacted.parquet");
        conn.execute_batch(&format!(
            "COPY {} TO '{}' (FORMAT PARQUET)",
            table,
            compacted_path.display()
        ))
        .map_err(ZzzError::Database)?;

        let size = std::fs::metadata(&compacted_path)
            .map(|m| m.len())
            .unwrap_or(0);
        let row_count: i64 = conn
            .query_row(&format!("SELECT COUNT(*) FROM {}", table), [], |row| {
                row.get(0)
            })
            .unwrap_or(0);

        // 4. Compute date range from all parts
        let date_start = parts.iter().map(|p| p.date_start).min().unwrap_or_default();
        let date_end = parts.iter().map(|p| p.date_end).max().unwrap_or_default();

        // 5. Compute checksum
        let data = std::fs::read(&compacted_path)?;
        let mut hasher = Sha256::new();
        hasher.update(&data);
        let checksum: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();

        // 6. Generate a unique compacted key. A fixed name such as
        // "<date>_compacted.parquet" collided when the same day was compacted
        // twice: the new file was uploaded over the old one and then deleted
        // as one of the "old" inputs.
        let suffix = &uuid::Uuid::new_v4().simple().to_string()[..8];
        let compacted_key = if date_start == date_end {
            format!("data/{}/{}_compacted_{}.parquet", table, date_start, suffix)
        } else {
            format!(
                "data/{}/{}_{}_compacted_{}.parquet",
                table, date_start, date_end, suffix
            )
        };

        // Every original flush file now contained in the compacted one.
        let mut sources: Vec<String> = Vec::new();
        for p in parts {
            if p.sources.is_empty() {
                sources.push(p.key.clone());
            } else {
                sources.extend(p.sources.iter().cloned());
            }
        }

        // 7. Upload compacted file
        self.s3
            .upload_file(site_id, &compacted_key, &compacted_path)
            .await?;

        // 8. Swap the entries in the manifest (under the manifest lock) BEFORE
        // deleting the old objects, so the manifest never points at deleted
        // files. If this fails the compacted upload is just an orphan.
        let old_keys: Vec<&str> = parts.iter().map(|p| p.key.as_str()).collect();
        let entry = PartitionEntry {
            key: compacted_key.clone(),
            table: table.to_string(),
            date_start,
            date_end,
            row_count: row_count as u64,
            size_bytes: size,
            checksum_sha256: checksum,
            created_at: Utc::now(),
            sources,
        };
        ManifestManager::new(&self.s3)
            .update(site_id, |m| {
                m.remove_partitions(&old_keys);
                m.add_partition(entry);
            })
            .await?;

        // 9. Delete old files (best effort; leftovers are unreferenced)
        for key in &old_keys {
            if let Err(e) = self.s3.delete_object(site_id, key).await {
                tracing::warn!("Could not delete compacted input {}: {}", key, e);
            }
        }

        tracing::info!(
            "Compacted {} files → {} ({} rows, {} bytes)",
            parts.len(),
            compacted_key,
            row_count,
            size
        );

        Ok(())
    }
}
