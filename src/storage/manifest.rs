use crate::error::{Result, ZzzError};
use crate::models::manifest::Manifest;
use crate::storage::s3::S3Store;

pub struct ManifestManager<'a> {
    s3: &'a S3Store,
}

impl<'a> ManifestManager<'a> {
    pub fn new(s3: &'a S3Store) -> Self {
        Self { s3 }
    }

    /// Load manifest.json from S3. Returns empty manifest if not found.
    pub async fn load(&self, site_id: &str) -> Result<Manifest> {
        match self.s3.get_object(site_id, "manifest.json").await {
            Ok(data) => {
                let manifest: Manifest = serde_json::from_slice(&data).map_err(|e| {
                    ZzzError::S3(format!("Failed to parse manifest: {}", e))
                })?;
                Ok(manifest)
            }
            Err(_) => {
                // Manifest doesn't exist yet, return empty
                Ok(Manifest::new(site_id.to_string()))
            }
        }
    }

    /// Save manifest.json to S3
    pub async fn save(&self, manifest: &Manifest) -> Result<()> {
        let data = serde_json::to_vec_pretty(manifest).map_err(|e| {
            ZzzError::S3(format!("Failed to serialize manifest: {}", e))
        })?;
        self.s3
            .put_object(&manifest.site_id, "manifest.json", data)
            .await
    }
}
