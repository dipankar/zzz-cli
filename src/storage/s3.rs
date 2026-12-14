use std::path::Path;
use std::time::Duration;

use aws_config::BehaviorVersion;
use aws_sdk_s3::Client;
use aws_sdk_s3::config::retry::RetryConfig;
use aws_sdk_s3::config::timeout::TimeoutConfig;
use aws_sdk_s3::config::{Credentials, Region};
use aws_sdk_s3::error::{ProvideErrorMetadata, SdkError};
use aws_sdk_s3::primitives::ByteStream;

use crate::config::S3Config;
use crate::error::{Result, ZzzError};

/// Attempts per S3 request (1 initial + 4 retries). The SDK's standard retry
/// mode uses exponential backoff with jitter and retries throttling (429/503
/// SlowDown), transient 5xx and connection/timeout errors.
const S3_MAX_ATTEMPTS: u32 = 5;
const S3_INITIAL_BACKOFF: Duration = Duration::from_millis(200);
const S3_MAX_BACKOFF: Duration = Duration::from_secs(10);
const S3_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const S3_READ_TIMEOUT: Duration = Duration::from_secs(60);

pub struct S3Store {
    client: Client,
    bucket: String,
    prefix: String,
    /// Serialises read-modify-write updates of manifest.json within this
    /// process (flush loop and compactor share one store).
    pub(crate) manifest_lock: tokio::sync::Mutex<()>,
}

#[derive(Debug, Clone)]
pub struct S3ObjectInfo {
    pub key: String,
    pub size: u64,
}

/// Map an SDK error onto a typed `ZzzError` so callers (and the CLI exit
/// code) can tell "not found" from "access denied" from "network down".
fn classify<E>(what: String, err: SdkError<E>) -> ZzzError
where
    E: ProvideErrorMetadata + std::error::Error + Send + Sync + 'static,
{
    let status = err.raw_response().map(|r| r.status().as_u16());
    let code = err.code().map(|c| c.to_string());
    let detail = aws_sdk_s3::error::DisplayErrorContext(&err).to_string();
    match (&err, status, code.as_deref()) {
        (SdkError::TimeoutError(_), _, _) | (SdkError::DispatchFailure(_), _, _) => {
            ZzzError::Network(format!("{what}: {detail}"))
        }
        (_, Some(404), _) | (_, _, Some("NoSuchKey" | "NotFound" | "NoSuchBucket")) => {
            ZzzError::NotFound(format!("{what}: {}", code.as_deref().unwrap_or("404")))
        }
        (_, Some(401 | 403), _)
        | (
            _,
            _,
            Some("AccessDenied" | "InvalidAccessKeyId" | "SignatureDoesNotMatch" | "ExpiredToken"),
        ) => ZzzError::Auth(format!("{what}: {detail}")),
        (_, Some(429), _) | (_, _, Some("SlowDown" | "Throttling" | "ThrottlingException")) => {
            ZzzError::RateLimited(format!("{what}: {detail}"))
        }
        _ => ZzzError::S3(format!("{what}: {detail}")),
    }
}

impl S3Store {
    pub async fn new(config: &S3Config) -> Result<Self> {
        if config.bucket.trim().is_empty() {
            return Err(ZzzError::Config("[lifecycle.s3].bucket must be set".into()));
        }
        let region = Region::new(config.region.clone());

        // Start from the default AWS config (env vars, profiles, instance
        // metadata) and layer our settings on top. The custom endpoint must
        // be applied in every case: previously it was dropped whenever
        // credentials came from the environment, sending MinIO/R2 traffic to
        // AWS.
        let sdk_config = aws_config::defaults(BehaviorVersion::latest())
            .region(region)
            .load()
            .await;
        let mut builder = aws_sdk_s3::config::Builder::from(&sdk_config)
            .retry_config(
                RetryConfig::standard()
                    .with_max_attempts(S3_MAX_ATTEMPTS)
                    .with_initial_backoff(S3_INITIAL_BACKOFF)
                    .with_max_backoff(S3_MAX_BACKOFF),
            )
            .timeout_config(
                TimeoutConfig::builder()
                    .connect_timeout(S3_CONNECT_TIMEOUT)
                    .read_timeout(S3_READ_TIMEOUT)
                    .build(),
            );

        // Custom endpoint for R2/MinIO/DO Spaces
        if !config.endpoint.is_empty() {
            builder = builder
                .endpoint_url(&config.endpoint)
                .force_path_style(true);
        }

        // Inline credentials override the default chain
        if let (Some(key_id), Some(secret)) = (&config.access_key_id, &config.secret_access_key) {
            let creds = Credentials::new(key_id, secret, None, None, "zzz-config");
            builder = builder.credentials_provider(creds);
        }

        Ok(Self {
            client: Client::from_conf(builder.build()),
            bucket: config.bucket.clone(),
            prefix: config.prefix.clone(),
            manifest_lock: tokio::sync::Mutex::new(()),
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
            .map_err(|e| classify(format!("put_object {full_key}"), e))?;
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
            .map_err(|e| classify(format!("upload {full_key}"), e))?;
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
            .map_err(|e| classify(format!("get_object {full_key}"), e))?;
        let bytes = resp
            .body
            .collect()
            .await
            .map_err(|e| ZzzError::Network(format!("read body {full_key}: {e}")))?;
        Ok(bytes.into_bytes().to_vec())
    }

    /// Like `get_object`, but a missing object is `Ok(None)` rather than an
    /// error. Any other failure (network, auth, throttling) is still an error.
    pub async fn get_object_opt(&self, site_id: &str, key: &str) -> Result<Option<Vec<u8>>> {
        match self.get_object(site_id, key).await {
            Ok(data) => Ok(Some(data)),
            Err(ZzzError::NotFound(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub async fn download_file(&self, site_id: &str, key: &str, local_path: &Path) -> Result<()> {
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
            .map_err(|e| classify(format!("delete {full_key}"), e))?;
        Ok(())
    }

    pub async fn delete_objects(&self, site_id: &str, keys: &[&str]) -> Result<()> {
        for key in keys {
            self.delete_object(site_id, key).await?;
        }
        Ok(())
    }

    /// List objects for one site, with keys relative to the site prefix.
    pub async fn list_objects(&self, site_id: &str, key_prefix: &str) -> Result<Vec<S3ObjectInfo>> {
        self.list_raw(
            self.full_key(site_id, key_prefix),
            self.full_key(site_id, ""),
        )
        .await
    }

    /// List every object under the store prefix, with keys relative to it
    /// (e.g. "example.com/manifest.json").
    pub async fn list_all(&self) -> Result<Vec<S3ObjectInfo>> {
        self.list_raw(self.prefix.clone(), self.prefix.clone())
            .await
    }

    async fn list_raw(
        &self,
        full_prefix: String,
        site_prefix: String,
    ) -> Result<Vec<S3ObjectInfo>> {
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
                .map_err(|e| classify(format!("list {full_prefix}"), e))?;

            for obj in resp.contents.unwrap_or_default() {
                if let Some(key) = obj.key {
                    // Strip the full prefix to return relative keys
                    let relative_key = key.strip_prefix(&site_prefix).unwrap_or(&key).to_string();
                    results.push(S3ObjectInfo {
                        key: relative_key,
                        size: obj.size.unwrap_or(0) as u64,
                    });
                }
            }

            if resp.is_truncated.unwrap_or(false) && resp.next_continuation_token.is_some() {
                continuation_token = resp.next_continuation_token;
            } else {
                break;
            }
        }

        Ok(results)
    }
}
