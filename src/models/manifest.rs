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

    /// Add a partition. Idempotent: an entry with the same key is replaced,
    /// so retrying an upload after a failed manifest write is safe.
    pub fn add_partition(&mut self, entry: PartitionEntry) {
        self.partitions.retain(|p| p.key != entry.key);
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
    /// For compacted files: every original flush key whose rows this file
    /// contains. Lets `zzz sync` skip a compacted file whose sources it has
    /// already imported.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn entry(key: &str) -> PartitionEntry {
        PartitionEntry {
            key: key.to_string(),
            table: "request_logs".into(),
            date_start: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            date_end: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            row_count: 1,
            size_bytes: 1,
            checksum_sha256: "x".into(),
            created_at: Utc::now(),
            sources: vec![],
        }
    }

    #[test]
    fn add_partition_is_idempotent() {
        let mut m = Manifest::new("s".into());
        m.add_partition(entry("a"));
        m.add_partition(entry("a"));
        m.add_partition(entry("b"));
        assert_eq!(m.partitions.len(), 2);
    }

    #[test]
    fn old_manifests_without_sources_still_parse() {
        let json = r#"{"site_id":"s","version":1,"updated_at":"2026-01-01T00:00:00Z","partitions":[
            {"key":"data/request_logs/a.parquet","table":"request_logs","date_start":"2026-01-01",
             "date_end":"2026-01-01","row_count":1,"size_bytes":1,"checksum_sha256":"x",
             "created_at":"2026-01-01T00:00:00Z"}]}"#;
        let m: Manifest = serde_json::from_str(json).unwrap();
        assert!(m.partitions[0].sources.is_empty());
    }
}
