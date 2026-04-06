use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Local sync state per site, stored at ~/.zzz/data/{alias}/sync_state.json
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SyncState {
    pub site_id: String,
    pub synced_partitions: HashMap<String, SyncedPartition>,
    pub last_sync_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Latest date of data synced into local DB. Incremental sync only fetches after this.
    pub last_synced_date: Option<chrono::NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncedPartition {
    pub key: String,
    pub checksum_sha256: String,
    pub local_path: String,
    pub row_count: u64,
}

impl SyncState {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&content)?)
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
}
