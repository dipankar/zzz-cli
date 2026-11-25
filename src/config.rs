use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::models::site::CliConfig;

/// Collector/server configuration (from zzz.toml)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectorConfig {
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub data: DataConfig,
    #[serde(default)]
    pub auth: AuthConfig,
    #[serde(default)]
    pub cors: CorsConfig,
    #[serde(default)]
    pub lifecycle: LifecycleConfig,
    #[serde(default)]
    pub geoip: GeoIpConfig,
    #[serde(default)]
    pub consent: ConsentConfig,
}

impl Default for CollectorConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            data: DataConfig::default(),
            auth: AuthConfig::default(),
            cors: CorsConfig::default(),
            lifecycle: LifecycleConfig::default(),
            geoip: GeoIpConfig::default(),
            consent: ConsentConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
        }
    }
}

fn default_host() -> String {
    "127.0.0.1".to_string()
}

fn default_port() -> u16 {
    3001
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataConfig {
    #[serde(default = "default_data_dir")]
    pub dir: String,
}

impl Default for DataConfig {
    fn default() -> Self {
        Self {
            dir: default_data_dir(),
        }
    }
}

fn default_data_dir() -> String {
    "data".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    #[serde(default)]
    pub keys: Vec<String>,
    #[serde(default)]
    pub ingest_requires_auth: bool,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            keys: Vec::new(),
            ingest_requires_auth: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorsConfig {
    #[serde(default)]
    pub allowed_origins: Vec<String>,
}

impl Default for CorsConfig {
    fn default() -> Self {
        Self {
            allowed_origins: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleConfig {
    #[serde(default = "default_compact_interval")]
    pub compact_interval_hours: u32,
    #[serde(default = "default_compact_hour")]
    pub compact_scheduled_hour: u32,
    #[serde(default = "default_split_days")]
    pub split_after_days: u32,
    #[serde(default = "default_archive_days")]
    pub archive_after_days: u32,
    #[serde(default = "default_max_storage")]
    pub max_local_storage_gb: u32,
    /// Buffer flush interval in seconds (for S3 mode)
    #[serde(default = "default_flush_interval")]
    pub flush_interval_secs: u64,
    /// Max rows in buffer before forcing a flush
    #[serde(default = "default_flush_max_rows")]
    pub flush_max_rows: u64,
    /// Number of files per day before compaction kicks in
    #[serde(default = "default_compaction_threshold")]
    pub compaction_threshold_files: u32,
    /// S3-compatible object storage (required)
    pub s3: S3Config,
}

impl Default for LifecycleConfig {
    fn default() -> Self {
        Self {
            compact_interval_hours: default_compact_interval(),
            compact_scheduled_hour: default_compact_hour(),
            split_after_days: default_split_days(),
            archive_after_days: default_archive_days(),
            max_local_storage_gb: default_max_storage(),
            flush_interval_secs: default_flush_interval(),
            flush_max_rows: default_flush_max_rows(),
            compaction_threshold_files: default_compaction_threshold(),
            s3: S3Config::default(),
        }
    }
}

fn default_compact_interval() -> u32 {
    24
}
fn default_compact_hour() -> u32 {
    3
}
fn default_split_days() -> u32 {
    90
}
fn default_archive_days() -> u32 {
    180
}
fn default_max_storage() -> u32 {
    10
}
fn default_flush_interval() -> u64 {
    300
}
fn default_flush_max_rows() -> u64 {
    10_000
}
fn default_compaction_threshold() -> u32 {
    10
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct S3Config {
    /// Leave empty for AWS S3; set for MinIO/R2/DO Spaces
    #[serde(default)]
    pub endpoint: String,
    pub bucket: String,
    #[serde(default = "default_s3_prefix")]
    pub prefix: String,
    #[serde(default = "default_region")]
    pub region: String,
    /// Optional inline credentials (prefer env vars AWS_ACCESS_KEY_ID/AWS_SECRET_ACCESS_KEY)
    pub access_key_id: Option<String>,
    pub secret_access_key: Option<String>,
}

impl Default for S3Config {
    fn default() -> Self {
        Self {
            endpoint: String::new(),
            bucket: "zzz-analytics".to_string(),
            prefix: default_s3_prefix(),
            region: default_region(),
            access_key_id: None,
            secret_access_key: None,
        }
    }
}

fn default_s3_prefix() -> String {
    "v1/".to_string()
}

fn default_region() -> String {
    "us-east-1".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoIpConfig {
    /// Path to MaxMind GeoLite2-City.mmdb file
    pub mmdb_path: Option<String>,
}

impl Default for GeoIpConfig {
    fn default() -> Self {
        Self { mmdb_path: None }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsentConfig {
    /// Consent mode: "exempt" (no banner, GDPR-exempt), "strict" (opt-in), "notice" (opt-out)
    #[serde(default = "default_consent_mode")]
    pub mode: String,
    /// Use daily-rotating salt for ip_hash (true = GDPR-exempt, false = persistent hash)
    #[serde(default = "default_daily_salt")]
    pub daily_salt: bool,
}

impl Default for ConsentConfig {
    fn default() -> Self {
        Self {
            mode: default_consent_mode(),
            daily_salt: default_daily_salt(),
        }
    }
}

fn default_consent_mode() -> String {
    "exempt".to_string()
}

fn default_daily_salt() -> bool {
    true
}

/// Load collector config from a TOML file
pub fn load_collector_config(path: &Path) -> crate::error::Result<CollectorConfig> {
    let content = std::fs::read_to_string(path).map_err(|e| {
        crate::error::ZzzError::Config(format!("Failed to read config file {}: {}", path.display(), e))
    })?;
    let config: CollectorConfig = toml::from_str(&content).map_err(|e| {
        crate::error::ZzzError::Config(format!("Failed to parse config: {}", e))
    })?;
    Ok(config)
}

/// Get the CLI config directory (~/.zzz/)
pub fn cli_config_dir() -> PathBuf {
    directories::BaseDirs::new()
        .map(|d| d.home_dir().join(".zzz"))
        .unwrap_or_else(|| PathBuf::from(".zzz"))
}

/// Load CLI config from ~/.zzz/config.toml
pub fn load_cli_config() -> crate::error::Result<CliConfig> {
    let config_path = cli_config_dir().join("config.toml");
    if !config_path.exists() {
        return Ok(CliConfig::default());
    }
    let content = std::fs::read_to_string(&config_path).map_err(|e| {
        crate::error::ZzzError::Config(format!("Failed to read CLI config: {}", e))
    })?;
    let config: CliConfig = toml::from_str(&content).map_err(|e| {
        crate::error::ZzzError::Config(format!("Failed to parse CLI config: {}", e))
    })?;
    Ok(config)
}

/// Save CLI config to ~/.zzz/config.toml
pub fn save_cli_config(config: &CliConfig) -> crate::error::Result<()> {
    let config_dir = cli_config_dir();
    std::fs::create_dir_all(&config_dir)?;
    let config_path = config_dir.join("config.toml");
    let content = toml::to_string_pretty(config).map_err(|e| {
        crate::error::ZzzError::Config(format!("Failed to serialize config: {}", e))
    })?;
    std::fs::write(&config_path, content)?;
    Ok(())
}
