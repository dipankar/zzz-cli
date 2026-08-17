use anyhow::Result;

use crate::models::site::OutputFormat;

/// Run GSC OAuth2 authentication
pub async fn auth(_site: Option<&str>, _manual: bool) -> Result<()> {
    // TODO: Implement OAuth2 flow
    println!("GSC authentication not yet implemented");
    println!("Will open browser for OAuth2 consent, then store tokens at ~/.zzz/tokens/");
    Ok(())
}

/// GSC overview
pub async fn overview(_site: Option<&str>, _range: &str, _format: OutputFormat) -> Result<()> {
    println!("GSC overview not yet implemented");
    Ok(())
}

/// GSC top pages
pub async fn pages(_site: Option<&str>, _range: &str, _format: OutputFormat) -> Result<()> {
    println!("GSC pages not yet implemented");
    Ok(())
}

/// GSC top queries
pub async fn queries(_site: Option<&str>, _range: &str, _limit: usize, _format: OutputFormat) -> Result<()> {
    println!("GSC queries not yet implemented");
    Ok(())
}

/// Pull GSC data to local cache
pub async fn pull(_site: Option<&str>, _range: &str) -> Result<()> {
    println!("GSC pull not yet implemented");
    Ok(())
}
