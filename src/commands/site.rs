use anyhow::Result;

use crate::config::{load_cli_config, save_cli_config};
use crate::models::site::{OutputFormat, SiteConfig};
use crate::output;

/// Add a new site
#[allow(clippy::too_many_arguments)] // mirrors the `zzz site add` flags 1:1
pub async fn add(
    alias: &str,
    name: &str,
    domain: &str,
    collector_url: &str,
    api_key: &str,
    s3_bucket: &str,
    s3_region: &str,
    s3_prefix: &str,
    s3_endpoint: Option<&str>,
) -> Result<()> {
    let mut config = load_cli_config()?;
    config.sites.insert(
        alias.to_string(),
        SiteConfig {
            name: name.to_string(),
            domain: domain.to_string(),
            collector_url: collector_url.to_string(),
            api_key: api_key.to_string(),
            gsc: None,
            bing: None,
            funnels: std::collections::HashMap::new(),
            s3: crate::config::S3Config {
                endpoint: s3_endpoint.unwrap_or("").to_string(),
                bucket: s3_bucket.to_string(),
                prefix: s3_prefix.to_string(),
                region: s3_region.to_string(),
                access_key_id: None,
                secret_access_key: None,
            },
            site_id: Some(domain.to_string()),
        },
    );
    if config.settings.default_site.is_none() {
        config.settings.default_site = Some(alias.to_string());
    }
    save_cli_config(&config)?;
    eprintln!("Site '{}' added successfully", alias);
    Ok(())
}

/// Remove a site
pub async fn remove(alias: &str) -> Result<()> {
    let mut config = load_cli_config()?;
    if config.sites.remove(alias).is_some() {
        if config.settings.default_site.as_deref() == Some(alias) {
            config.settings.default_site = config.sites.keys().next().cloned();
        }
        save_cli_config(&config)?;
        eprintln!("Site '{}' removed", alias);
    } else {
        return Err(crate::error::ZzzError::NotFound(format!("Site '{}' not found", alias)).into());
    }
    Ok(())
}

/// List all sites
pub async fn list(format: OutputFormat) -> Result<()> {
    let config = load_cli_config()?;
    let sites: Vec<serde_json::Value> = config
        .sites
        .iter()
        .map(|(alias, site)| {
            let is_default = config.settings.default_site.as_deref() == Some(alias.as_str());
            serde_json::json!({
                "alias": alias,
                "name": site.name,
                "domain": site.domain,
                "collector_url": site.collector_url,
                "default": is_default,
                "gsc": site.gsc.is_some(),
                "bing": site.bing.is_some(),
            })
        })
        .collect();
    output::render(&sites, format)?;
    Ok(())
}

/// Switch default site
pub async fn switch(alias: &str) -> Result<()> {
    let mut config = load_cli_config()?;
    if config.sites.contains_key(alias) {
        config.settings.default_site = Some(alias.to_string());
        save_cli_config(&config)?;
        eprintln!("Default site switched to '{}'", alias);
    } else {
        return Err(crate::error::ZzzError::NotFound(format!("Site '{}' not found", alias)).into());
    }
    Ok(())
}

/// Check site connectivity
pub async fn status(alias: Option<&str>, format: OutputFormat) -> Result<()> {
    let config = load_cli_config()?;
    let target_alias = alias
        .map(|s| s.to_string())
        .or(config.settings.default_site.clone())
        .ok_or_else(|| {
            crate::error::ZzzError::Usage(
                "No site specified and no default site set (use --site or `zzz site switch`)"
                    .into(),
            )
        })?;

    let site = config.sites.get(&target_alias).ok_or_else(|| {
        crate::error::ZzzError::NotFound(format!("Site '{}' not found", target_alias))
    })?;

    let client = crate::client::collector::CollectorClient::new(site);
    match client.health().await {
        Ok(health) => {
            let status = serde_json::json!({
                "alias": target_alias,
                "domain": site.domain,
                "collector": "connected",
                "health": health,
                "gsc_configured": site.gsc.is_some(),
                "bing_configured": site.bing.is_some(),
            });
            output::render(&status, format)?;
        }
        Err(e) => {
            let status = serde_json::json!({
                "alias": target_alias,
                "domain": site.domain,
                "collector": "unreachable",
                "error": e.to_string(),
            });
            output::render(&status, format)?;
        }
    }
    Ok(())
}
