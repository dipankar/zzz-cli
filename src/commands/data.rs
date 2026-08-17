use anyhow::Result;

use crate::client::collector::CollectorClient;
use crate::config::load_cli_config;
use crate::models::site::OutputFormat;
use crate::output;

/// Show data lifecycle status
pub async fn status(site: Option<&str>, format: OutputFormat) -> Result<()> {
    let config = load_cli_config()?;
    let alias = site
        .map(|s| s.to_string())
        .or(config.settings.default_site.clone())
        .ok_or_else(|| anyhow::anyhow!("No site specified"))?;
    let site_config = config.sites.get(&alias).ok_or_else(|| anyhow::anyhow!("Site '{}' not found", alias))?;
    let client = CollectorClient::new(site_config);
    let data = client.data_status(Some(&site_config.domain)).await?;
    output::render(&data, format)?;
    Ok(())
}

/// Trigger compaction
pub async fn compact(site: Option<&str>, format: OutputFormat) -> Result<()> {
    let config = load_cli_config()?;
    let alias = site
        .map(|s| s.to_string())
        .or(config.settings.default_site.clone())
        .ok_or_else(|| anyhow::anyhow!("No site specified"))?;
    let site_config = config.sites.get(&alias).ok_or_else(|| anyhow::anyhow!("Site '{}' not found", alias))?;
    let client = CollectorClient::new(site_config);
    let data = client.compact().await?;
    output::render(&data, format)?;
    Ok(())
}

/// Split old data into partitions
pub async fn split(_site: Option<&str>, _before_days: u32) -> Result<()> {
    println!("Data splitting not yet implemented");
    Ok(())
}

/// Archive partition to S3
pub async fn archive(_site: Option<&str>, _partition: &str) -> Result<()> {
    println!("Data archival not yet implemented");
    Ok(())
}

/// Restore partition from S3
pub async fn restore(_site: Option<&str>, _partition: &str) -> Result<()> {
    println!("Data restore not yet implemented");
    Ok(())
}

/// Delete partition
pub async fn delete(_site: Option<&str>, _partition: &str) -> Result<()> {
    println!("Data deletion not yet implemented");
    Ok(())
}
