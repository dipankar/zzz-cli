use anyhow::Result;

use crate::models::site::OutputFormat;

/// Show local database stats
pub async fn stats(_format: OutputFormat) -> Result<()> {
    let config_dir = crate::config::cli_config_dir();
    let data_dir = config_dir.join("data");

    if !data_dir.exists() {
        println!("No local data cached yet. Run `zzz analytics pull` to cache data.");
        return Ok(());
    }

    // List DuckDB files in data dir
    for entry in std::fs::read_dir(&data_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("duckdb") {
            let size = std::fs::metadata(&path)?.len();
            println!(
                "  {} — {} bytes",
                path.file_name().unwrap_or_default().to_string_lossy(),
                size,
            );
        }
    }
    Ok(())
}

/// Compact local database
pub async fn compact() -> Result<()> {
    println!("Local DB compaction not yet implemented");
    Ok(())
}

/// Clear local cached data
pub async fn clear(_source: Option<&str>) -> Result<()> {
    println!("Local DB clear not yet implemented");
    Ok(())
}
