use anyhow::Result;

use crate::models::site::OutputFormat;

/// Combine pages data from collector + GSC + Bing
pub async fn pages(_site: Option<&str>, _range: &str, _format: OutputFormat) -> Result<()> {
    println!("Combined pages view not yet implemented");
    println!("Will join collector analytics + GSC + Bing data by page URL path");
    Ok(())
}

/// Combined overview across all sources
pub async fn overview(_site: Option<&str>, _range: &str, _format: OutputFormat) -> Result<()> {
    println!("Combined overview not yet implemented");
    println!("Will show unified dashboard: site views + organic search + Bing data");
    Ok(())
}
