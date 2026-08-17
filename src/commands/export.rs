use anyhow::Result;

use crate::models::site::OutputFormat;

/// Export data from local cache
pub async fn run(
    _site: Option<&str>,
    _source: Option<&str>,
    _format: OutputFormat,
    _output: Option<&str>,
) -> Result<()> {
    println!("Export not yet implemented");
    println!("Will export combined data as JSON/CSV/Parquet");
    Ok(())
}
