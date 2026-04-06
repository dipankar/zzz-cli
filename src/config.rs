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
}

impl Default for CollectorConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            data: DataConfig::default(),
            auth: AuthConfig::default(),
            cors: CorsConfig::default(),
            lifecycle: LifecycleConfig::default(),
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
    #[serde(default)]
    pub s3: Option<S3Config>,
}

impl Default for LifecycleConfig {
    fn default() -> Self {
        Self {
            compact_interval_hours: default_compact_interval(),
            compact_scheduled_hour: default_compact_hour(),
            split_after_days: default_split_days(),
            archive_after_days: default_archive_days(),
            max_local_storage_gb: default_max_storage(),
            s3: None,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct S3Config {
    #[serde(default)]
    pub endpoint: String,
    pub bucket: String,
    #[serde(default = "default_s3_prefix")]
    pub prefix: String,
    #[serde(default = "default_region")]
    pub region: String,
}

fn default_s3_prefix() -> String {
    "v1/".to_string()
}

fn default_region() -> String {
    "us-east-1".to_string()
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
