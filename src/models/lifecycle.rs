use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// Status of a data partition
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PartitionStatus {
    Active,
    Archived,
    Deleted,
}

impl std::fmt::Display for PartitionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Active => write!(f, "active"),
            Self::Archived => write!(f, "archived"),
            Self::Deleted => write!(f, "deleted"),
        }
    }
}

/// A data partition (time-bounded chunk of analytics data)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataPartition {
    pub partition_id: String,
    pub site_id: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub row_count: u64,
    pub size_bytes: u64,
    pub status: PartitionStatus,
    pub archived_at: Option<DateTime<Utc>>,
    pub archive_path: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Data lifecycle status summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleStatus {
    pub site_id: String,
    pub active_period_start: Option<NaiveDate>,
    pub active_period_end: Option<NaiveDate>,
    pub active_row_count: u64,
    pub active_size_bytes: u64,
    pub partitions: Vec<DataPartition>,
    pub max_local_storage_bytes: u64,
    pub current_local_storage_bytes: u64,
}

/// Compaction result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompactionResult {
    pub rows_before: u64,
    pub rows_after: u64,
    pub size_before_bytes: u64,
    pub size_after_bytes: u64,
    pub duration_ms: u64,
}
