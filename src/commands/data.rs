use std::sync::Arc;

use anyhow::Result;

use crate::client::collector::CollectorClient;
use crate::config::load_cli_config;
use crate::lifecycle::compactor::Compactor;
use crate::models::site::OutputFormat;
use crate::output;
use crate::storage::s3::S3Store;

/// Show data lifecycle status
pub async fn status(site: Option<&str>, format: OutputFormat) -> Result<()> {
    let config = load_cli_config()?;
    let alias = site
        .map(|s| s.to_string())
        .or(config.settings.default_site.clone())
        .ok_or_else(|| {
            crate::error::ZzzError::Usage(
                "No site specified and no default site set (use --site or `zzz site switch`)"
                    .into(),
            )
        })?;
    let site_config = config
        .sites
        .get(&alias)
        .ok_or_else(|| crate::error::ZzzError::NotFound(format!("Site '{}' not found", alias)))?;
    let client = CollectorClient::new(site_config);
    let data = client.data_status(Some(&site_config.domain)).await?;
    output::render(&data, format)?;
    Ok(())
}

/// Trigger compaction on S3 — merges small Parquet files into larger ones
pub async fn compact(site: Option<&str>, format: OutputFormat) -> Result<()> {
    let config = load_cli_config()?;
    let alias = site
        .map(|s| s.to_string())
        .or(config.settings.default_site.clone())
        .ok_or_else(|| {
            crate::error::ZzzError::Usage(
                "No site specified and no default site set (use --site or `zzz site switch`)"
                    .into(),
            )
        })?;
    let site_config = config
        .sites
        .get(&alias)
        .ok_or_else(|| crate::error::ZzzError::NotFound(format!("Site '{}' not found", alias)))?;

    let site_id = site_config
        .site_id
        .as_deref()
        .unwrap_or(&site_config.domain);
    eprintln!("Compacting S3 data for site '{}'...", site_id);

    let s3 = Arc::new(S3Store::new(&site_config.s3).await?);
    let compactor = Compactor::new(s3, "data".to_string(), 2); // threshold=2 for on-demand

    let report = compactor.compact_site(site_id).await?;
    let data = serde_json::json!({
        "site_id": report.site_id,
        "daily_compactions": report.daily_compactions,
        "monthly_compactions": report.monthly_compactions,
        "files_before": report.files_before,
        "files_after": report.files_after,
    });
    output::render(&data, format)?;
    Ok(())
}

/// Split old data into partitions
pub async fn split(_site: Option<&str>, _before_days: u32) -> Result<()> {
    crate::commands::not_implemented("Data splitting")
}

/// Archive partition to S3
pub async fn archive(_site: Option<&str>, _partition: &str) -> Result<()> {
    crate::commands::not_implemented("Data archival")
}

/// Restore partition from S3
pub async fn restore(_site: Option<&str>, _partition: &str) -> Result<()> {
    crate::commands::not_implemented("Data restore")
}

/// Delete partition
pub async fn delete(_site: Option<&str>, _partition: &str) -> Result<()> {
    crate::commands::not_implemented("Data deletion")
}

/// Erase data for GDPR right to erasure
pub async fn erase(
    site: Option<&str>,
    ip_hash: Option<&str>,
    session_id: Option<&str>,
    confirm: bool,
    format: OutputFormat,
) -> Result<()> {
    if ip_hash.is_none() && session_id.is_none() {
        return Err(
            crate::error::ZzzError::Usage("Must specify --ip-hash or --session-id".into()).into(),
        );
    }

    if !confirm {
        eprintln!("WARNING: This will permanently delete all data matching the criteria.");
        eprintln!("This action cannot be undone.");
        if let Some(h) = ip_hash {
            eprintln!("  --ip-hash: {}", h);
        }
        if let Some(s) = session_id {
            eprintln!("  --session-id: {}", s);
        }
        eprintln!("\nRun with --confirm to proceed.");
        return Ok(());
    }

    let config = load_cli_config()?;
    let alias = site
        .map(|s| s.to_string())
        .or(config.settings.default_site.clone())
        .ok_or_else(|| {
            crate::error::ZzzError::Usage(
                "No site specified and no default site set (use --site or `zzz site switch`)"
                    .into(),
            )
        })?;
    let site_config = config
        .sites
        .get(&alias)
        .ok_or_else(|| crate::error::ZzzError::NotFound(format!("Site '{}' not found", alias)))?;

    let client = CollectorClient::new(site_config);
    let body = serde_json::json!({
        "ip_hash": ip_hash,
        "session_id": session_id,
    });
    let data = client.erase(&body).await?;
    output::render(&data, format)?;
    Ok(())
}
