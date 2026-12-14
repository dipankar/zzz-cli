use anyhow::Result;

use crate::models::site::OutputFormat;

/// Bing overview
pub async fn overview(_site: Option<&str>, _range: &str, _format: OutputFormat) -> Result<()> {
    crate::commands::not_implemented("Bing overview")
}

/// Bing top pages
pub async fn pages(_site: Option<&str>, _range: &str, _format: OutputFormat) -> Result<()> {
    crate::commands::not_implemented("Bing pages")
}

/// Pull Bing data to local cache
pub async fn pull(_site: Option<&str>, _range: &str) -> Result<()> {
    crate::commands::not_implemented("Bing pull")
}
