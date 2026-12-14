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

    /// Load manifest.json from S3. Returns an empty manifest only if the
    /// object does not exist; any other failure is an error. (Treating every
    /// error as "missing" used to let a transient S3 failure overwrite the
    /// manifest with a single partition, orphaning all earlier data.)
    pub async fn load(&self, site_id: &str) -> Result<Manifest> {
        match self.s3.get_object_opt(site_id, "manifest.json").await? {
            Some(data) => serde_json::from_slice(&data)
                .map_err(|e| ZzzError::S3(format!("Failed to parse manifest for {site_id}: {e}"))),
            None => Ok(Manifest::new(site_id.to_string())),
        }
    }

    /// Save manifest.json to S3
    pub async fn save(&self, manifest: &Manifest) -> Result<()> {
        let data = serde_json::to_vec_pretty(manifest)
            .map_err(|e| ZzzError::S3(format!("Failed to serialize manifest: {}", e)))?;
        self.s3
            .put_object(&manifest.site_id, "manifest.json", data)
            .await
    }

    /// Load, modify and save the manifest while holding the store's manifest
    /// lock, so concurrent flushes and compactions in this process cannot
    /// overwrite each other's changes.
    pub async fn update<F>(&self, site_id: &str, f: F) -> Result<Manifest>
    where
        F: FnOnce(&mut Manifest),
    {
        let _guard = self.s3.manifest_lock.lock().await;
        let mut manifest = self.load(site_id).await?;
        f(&mut manifest);
        self.save(&manifest).await?;
        Ok(manifest)
    }
}
