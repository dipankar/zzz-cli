use anyhow::Result;

use crate::models::site::OutputFormat;

/// Run GSC OAuth2 authentication
pub async fn auth(_site: Option<&str>, _manual: bool) -> Result<()> {
    crate::commands::not_implemented("GSC authentication")
}

/// GSC overview
pub async fn overview(_site: Option<&str>, _range: &str, _format: OutputFormat) -> Result<()> {
    crate::commands::not_implemented("GSC overview")
}

/// GSC top pages
pub async fn pages(_site: Option<&str>, _range: &str, _format: OutputFormat) -> Result<()> {
    crate::commands::not_implemented("GSC pages")
}

/// GSC top queries
pub async fn queries(
    _site: Option<&str>,
    _range: &str,
    _limit: usize,
    _format: OutputFormat,
) -> Result<()> {
    crate::commands::not_implemented("GSC queries")
}

/// Pull GSC data to local cache
pub async fn pull(_site: Option<&str>, _range: &str) -> Result<()> {
    crate::commands::not_implemented("GSC pull")
}
