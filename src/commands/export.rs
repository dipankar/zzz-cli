use anyhow::Result;

use crate::models::site::OutputFormat;

/// Export data from local cache
pub async fn run(
    _site: Option<&str>,
    _source: Option<&str>,
    _format: OutputFormat,
    _output: Option<&str>,
) -> Result<()> {
    crate::commands::not_implemented("Export")
}
