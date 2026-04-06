use std::path::Path;

use aws_config::BehaviorVersion;
use aws_sdk_s3::config::{Credentials, Region};
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::Client;

use crate::config::S3Config;
use crate::error::{Result, ZzzError};

pub struct S3Store {
    client: Client,
    bucket: String,
    prefix: String,
}

#[derive(Debug, Clone)]
pub struct S3ObjectInfo {
    pub key: String,
    pub size: u64,
}

impl S3Store {
    pub async fn new(config: &S3Config) -> Result<Self> {
        let region = Region::new(config.region.clone());

        let mut s3_config_builder = aws_sdk_s3::Config::builder().region(region.clone());

        // Custom endpoint for R2/MinIO/DO Spaces
        if !config.endpoint.is_empty() {
            s3_config_builder = s3_config_builder
                .endpoint_url(&config.endpoint)
                .force_path_style(true);
        }

        // Inline credentials or fall back to env/instance profile
        if let (Some(key_id), Some(secret)) =
            (&config.access_key_id, &config.secret_access_key)
        {
            let creds = Credentials::new(key_id, secret, None, None, "zzz-config");
            s3_config_builder = s3_config_builder.credentials_provider(creds);
        } else {
            // Use default AWS credential chain (env vars, instance profile, etc.)
            let sdk_config = aws_config::defaults(BehaviorVersion::latest())
                .region(region)
                .load()
                .await;
            let client = Client::new(&sdk_config);
            return Ok(Self {
                client,
                bucket: config.bucket.clone(),
                prefix: config.prefix.clone(),
            });
        }

        let client = Client::from_conf(s3_config_builder.build());
        Ok(Self {
            client,
            bucket: config.bucket.clone(),
            prefix: config.prefix.clone(),
        })
    }

    fn full_key(&self, site_id: &str, key: &str) -> String {
        format!("{}{}/{}", self.prefix, site_id, key)
    }

    pub async fn put_object(&self, site_id: &str, key: &str, body: Vec<u8>) -> Result<()> {
        let full_key = self.full_key(site_id, key);
        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(&full_key)
            .body(ByteStream::from(body))
            .send()
            .await
            .map_err(|e| ZzzError::S3(format!("put_object {}: {}", full_key, e)))?;
        Ok(())
    }

    pub async fn upload_file(&self, site_id: &str, key: &str, local_path: &Path) -> Result<()> {
        let full_key = self.full_key(site_id, key);
        let body = ByteStream::from_path(local_path)
            .await
            .map_err(|e| ZzzError::S3(format!("read file {}: {}", local_path.display(), e)))?;
        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(&full_key)
            .body(body)
            .send()
            .await
            .map_err(|e| ZzzError::S3(format!("upload {}: {}", full_key, e)))?;
        Ok(())
    }

    pub async fn get_object(&self, site_id: &str, key: &str) -> Result<Vec<u8>> {
        let full_key = self.full_key(site_id, key);
        let resp = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(&full_key)
            .send()
            .await
            .map_err(|e| ZzzError::S3(format!("get_object {}: {}", full_key, e)))?;
        let bytes = resp
            .body
            .collect()
            .await
            .map_err(|e| ZzzError::S3(format!("read body {}: {}", full_key, e)))?;
        Ok(bytes.into_bytes().to_vec())
    }

    pub async fn download_file(
        &self,
        site_id: &str,
        key: &str,
        local_path: &Path,
    ) -> Result<()> {
        let data = self.get_object(site_id, key).await?;
        if let Some(parent) = local_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(local_path, &data)?;
        Ok(())
    }

    pub async fn delete_object(&self, site_id: &str, key: &str) -> Result<()> {
        let full_key = self.full_key(site_id, key);
        self.client
            .delete_object()
            .bucket(&self.bucket)
            .key(&full_key)
            .send()
            .await
            .map_err(|e| ZzzError::S3(format!("delete {}: {}", full_key, e)))?;
        Ok(())
    }

    pub async fn delete_objects(&self, site_id: &str, keys: &[&str]) -> Result<()> {
        for key in keys {
            self.delete_object(site_id, key).await?;
        }
        Ok(())
    }

    pub async fn list_objects(&self, site_id: &str, key_prefix: &str) -> Result<Vec<S3ObjectInfo>> {
        let full_prefix = self.full_key(site_id, key_prefix);
        let mut results = Vec::new();
        let mut continuation_token: Option<String> = None;

        loop {
            let mut req = self
                .client
                .list_objects_v2()
                .bucket(&self.bucket)
                .prefix(&full_prefix);

            if let Some(token) = &continuation_token {
                req = req.continuation_token(token);
            }

            let resp = req
                .send()
                .await
                .map_err(|e| ZzzError::S3(format!("list {}: {}", full_prefix, e)))?;

            if let Some(contents) = resp.contents {
                for obj in contents {
                    if let Some(key) = obj.key {
                        // Strip the full prefix to return relative keys
                        let site_prefix = self.full_key(site_id, "");
                        let relative_key = key
                            .strip_prefix(&site_prefix)
                            .unwrap_or(&key)
                            .to_string();
                        results.push(S3ObjectInfo {
                            key: relative_key,
                            size: obj.size.unwrap_or(0) as u64,
                        });
                    }
                }
            }

            if resp.is_truncated.unwrap_or(false) {
                continuation_token = resp.next_continuation_token;
            } else {
                break;
            }
        }

        Ok(results)
    }
}
