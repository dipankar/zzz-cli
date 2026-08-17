use anyhow::Result;

use crate::models::site::OutputFormat;

/// Bing overview
pub async fn overview(_site: Option<&str>, _range: &str, _format: OutputFormat) -> Result<()> {
    println!("Bing overview not yet implemented");
    Ok(())
}

/// Bing top pages
pub async fn pages(_site: Option<&str>, _range: &str, _format: OutputFormat) -> Result<()> {
    println!("Bing pages not yet implemented");
    Ok(())
}

/// Pull Bing data to local cache
pub async fn pull(_site: Option<&str>, _range: &str) -> Result<()> {
    println!("Bing pull not yet implemented");
    Ok(())
}
