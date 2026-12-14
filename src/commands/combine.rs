use anyhow::Result;

use crate::models::site::OutputFormat;

/// Combine pages data from collector + GSC + Bing
pub async fn pages(_site: Option<&str>, _range: &str, _format: OutputFormat) -> Result<()> {
    crate::commands::not_implemented("Combined pages view")
}

/// Combined overview across all sources
pub async fn overview(_site: Option<&str>, _range: &str, _format: OutputFormat) -> Result<()> {
    crate::commands::not_implemented("Combined overview")
}
