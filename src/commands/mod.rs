pub mod analytics;
pub mod bing;
pub mod combine;
pub mod data;
pub mod db;
pub mod export;
pub mod funnel;
pub mod gsc;
pub mod ingest;
pub mod insights;
pub mod realtime;
pub mod schema;
pub mod serve;
pub mod site;
pub mod sync;

use crate::config::load_cli_config;
use crate::error::ZzzError;
use crate::models::site::SiteConfig;

/// Resolve `--site` (or the default site) to its alias and config.
pub fn resolve_site(site_alias: Option<&str>) -> Result<(String, SiteConfig), ZzzError> {
    let config = load_cli_config()?;
    let alias = site_alias
        .map(|s| s.to_string())
        .or(config.settings.default_site.clone())
        .ok_or_else(|| {
            ZzzError::Usage(
                "No site specified and no default site set (use --site or `zzz site switch`)"
                    .into(),
            )
        })?;
    let site = config
        .sites
        .get(&alias)
        .cloned()
        .ok_or_else(|| ZzzError::NotFound(format!("Site '{}' not found", alias)))?;
    Ok((alias, site))
}

/// Error for commands that exist in the CLI but are not implemented yet.
pub fn not_implemented(what: &str) -> anyhow::Result<()> {
    Err(ZzzError::NotImplemented(format!("{what} is not implemented yet (see the roadmap)")).into())
}
