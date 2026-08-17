use anyhow::Result;

use crate::client::collector::CollectorClient;
use crate::config::load_cli_config;
use crate::models::site::OutputFormat;
use crate::output;

/// Show real-time analytics
pub async fn run(site: Option<&str>, format: OutputFormat) -> Result<()> {
    let config = load_cli_config()?;
    let alias = site
        .map(|s| s.to_string())
        .or(config.settings.default_site.clone())
        .ok_or_else(|| anyhow::anyhow!("No site specified and no default site set"))?;
    let site_config = config
        .sites
        .get(&alias)
        .ok_or_else(|| anyhow::anyhow!("Site '{}' not found", alias))?;

    let client = CollectorClient::new(site_config);
    let data = client.realtime().await?;
    output::render(&data, format)?;
    Ok(())
}
