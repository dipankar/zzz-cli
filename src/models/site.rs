use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Global CLI configuration stored at ~/.zzz/config.toml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliConfig {
    #[serde(default)]
    pub settings: CliSettings,
    #[serde(default)]
    pub sites: HashMap<String, SiteConfig>,
}

impl Default for CliConfig {
    fn default() -> Self {
        Self {
            settings: CliSettings::default(),
            sites: HashMap::new(),
        }
    }
}

/// Global CLI settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliSettings {
    pub default_site: Option<String>,
    /// Default output format. When unset, the CLI prints a table on a
    /// terminal and JSON when stdout is piped/redirected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_format: Option<OutputFormat>,
}

impl Default for CliSettings {
    fn default() -> Self {
        Self {
            default_site: None,
            output_format: None,
        }
    }
}

/// Output format for CLI
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    Table,
    Json,
    Csv,
}

impl Default for OutputFormat {
    fn default() -> Self {
        Self::Table
    }
}

impl std::fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Table => write!(f, "table"),
            Self::Json => write!(f, "json"),
            Self::Csv => write!(f, "csv"),
        }
    }
}

/// Configuration for a single site
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteConfig {
    pub name: String,
    pub domain: String,
    pub collector_url: String,
    pub api_key: String,
    #[serde(default)]
    pub gsc: Option<GscConfig>,
    #[serde(default)]
    pub bing: Option<BingConfig>,
    #[serde(default)]
    pub funnels: HashMap<String, FunnelConfig>,
    /// S3-compatible object storage for syncing analytics data
    pub s3: crate::config::S3Config,
    /// Site ID on the collector (defaults to domain if not set)
    #[serde(default)]
    pub site_id: Option<String>,
}

/// Saved funnel configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunnelConfig {
    pub name: String,
    pub steps: Vec<String>,
}

/// Google Search Console configuration for a site
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GscConfig {
    pub property_url: String,
}

/// Bing Webmaster Tools configuration for a site
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BingConfig {
    pub api_key: String,
    pub site_url: String,
}
