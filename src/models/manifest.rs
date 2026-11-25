use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// S3 manifest tracking all Parquet partitions for a site
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub site_id: String,
    pub version: u32,
    pub updated_at: DateTime<Utc>,
    pub partitions: Vec<PartitionEntry>,
}

impl Manifest {
    pub fn new(site_id: String) -> Self {
        Self {
            site_id,
            version: 1,
            updated_at: Utc::now(),
            partitions: Vec::new(),
        }
    }

    pub fn add_partition(&mut self, entry: PartitionEntry) {
        self.partitions.push(entry);
        self.updated_at = Utc::now();
    }

    pub fn remove_partitions(&mut self, keys: &[&str]) {
        self.partitions.retain(|p| !keys.contains(&p.key.as_str()));
        self.updated_at = Utc::now();
    }

    pub fn partitions_for_table(&self, table: &str) -> Vec<&PartitionEntry> {
        self.partitions
            .iter()
            .filter(|p| p.table == table)
            .collect()
    }
}

/// A single Parquet file on S3
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartitionEntry {
    /// S3 key relative to site prefix (e.g. "data/request_logs/2026-04-06T10-15.parquet")
    pub key: String,
    /// Which table: request_logs, engagement_events, form_submissions, sessions
    pub table: String,
    pub date_start: NaiveDate,
    pub date_end: NaiveDate,
    pub row_count: u64,
    pub size_bytes: u64,
    pub checksum_sha256: String,
    pub created_at: DateTime<Utc>,
}
