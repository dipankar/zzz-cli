use anyhow::Result;

use crate::client::collector::CollectorClient;
use crate::config::load_cli_config;
use crate::models::site::OutputFormat;
use crate::output;

fn get_client(site_alias: Option<&str>) -> Result<(CollectorClient, String)> {
    let config = load_cli_config()?;
    let alias = site_alias
        .map(|s| s.to_string())
        .or(config.settings.default_site.clone())
        .ok_or_else(|| {
            crate::error::ZzzError::Usage(
                "No site specified and no default site set (use --site or `zzz site switch`)"
                    .into(),
            )
        })?;
    let site = config
        .sites
        .get(&alias)
        .ok_or_else(|| crate::error::ZzzError::NotFound(format!("Site '{}' not found", alias)))?;
    Ok((CollectorClient::new(site), site.domain.clone()))
}

/// Analytics overview
pub async fn overview(site: Option<&str>, range: &str, format: OutputFormat) -> Result<()> {
    let (client, domain) = get_client(site)?;
    let data = client.overview(range, Some(&domain)).await?;
    output::render(&data, format)?;
    Ok(())
}

/// Top pages
pub async fn pages(
    site: Option<&str>,
    range: &str,
    limit: usize,
    format: OutputFormat,
) -> Result<()> {
    let (client, domain) = get_client(site)?;
    let query = serde_json::json!({
        "site_id": domain,
        "date_range": { "start": range_start(range), "end": today() },
        "dimensions": ["page"],
        "metrics": ["views", "unique_visitors"],
        "order_by": [{ "field": "views", "direction": "desc" }],
        "limit": limit,
    });
    let data = client.query(&query).await?;
    output::render(&data, format)?;
    Ok(())
}

/// Top referrers
pub async fn referrers(site: Option<&str>, range: &str, format: OutputFormat) -> Result<()> {
    let (client, domain) = get_client(site)?;
    let query = serde_json::json!({
        "site_id": domain,
        "date_range": { "start": range_start(range), "end": today() },
        "dimensions": ["referrer"],
        "metrics": ["views", "unique_visitors"],
        "order_by": [{ "field": "views", "direction": "desc" }],
        "limit": 50,
    });
    let data = client.query(&query).await?;
    output::render(&data, format)?;
    Ok(())
}

/// Device breakdown
pub async fn devices(site: Option<&str>, range: &str, format: OutputFormat) -> Result<()> {
    let (client, domain) = get_client(site)?;
    let query = serde_json::json!({
        "site_id": domain,
        "date_range": { "start": range_start(range), "end": today() },
        "dimensions": ["device_type"],
        "metrics": ["views", "unique_visitors"],
        "order_by": [{ "field": "views", "direction": "desc" }],
    });
    let data = client.query(&query).await?;
    output::render(&data, format)?;
    Ok(())
}

/// Country breakdown
pub async fn countries(site: Option<&str>, range: &str, format: OutputFormat) -> Result<()> {
    let (client, domain) = get_client(site)?;
    let query = serde_json::json!({
        "site_id": domain,
        "date_range": { "start": range_start(range), "end": today() },
        "dimensions": ["country"],
        "metrics": ["views", "unique_visitors"],
        "order_by": [{ "field": "views", "direction": "desc" }],
        "limit": 50,
    });
    let data = client.query(&query).await?;
    output::render(&data, format)?;
    Ok(())
}

/// Structured query
pub async fn query(site: Option<&str>, json: &str, format: OutputFormat) -> Result<()> {
    let (client, _) = get_client(site)?;
    let req: serde_json::Value = serde_json::from_str(json)?;
    let data = client.query(&req).await?;
    output::render(&data, format)?;
    Ok(())
}

/// Raw SQL query
pub async fn sql(site: Option<&str>, sql_str: &str, format: OutputFormat) -> Result<()> {
    let (client, _) = get_client(site)?;
    let data = client.sql(sql_str, 10000).await?;
    output::render(&data, format)?;
    Ok(())
}

/// Funnel analysis
pub async fn funnel(
    site: Option<&str>,
    steps: &[String],
    range: &str,
    format: OutputFormat,
) -> Result<()> {
    let (client, domain) = get_client(site)?;
    // Build funnel as sequential SQL queries
    let mut results = Vec::new();
    for step in steps {
        let sql = format!(
            "SELECT COUNT(DISTINCT ip_hash) as visitors FROM request_logs WHERE site_id = '{}' AND path = '{}' AND timestamp >= '{}' AND status_code = 200 AND is_bot = false",
            domain.replace('\'', "''"),
            step.replace('\'', "''"),
            range_start(range),
        );
        let data = client.sql(&sql, 1).await?;
        let visitors = data
            .as_array()
            .and_then(|a| a.first())
            .and_then(|r| r.get("visitors"))
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        results.push(serde_json::json!({
            "step": step,
            "visitors": visitors,
        }));
    }
    output::render(&results, format)?;
    Ok(())
}

fn today() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}

fn range_start(range: &str) -> String {
    let days = range
        .strip_suffix('d')
        .and_then(|n| n.parse::<i64>().ok())
        .unwrap_or(30);
    (chrono::Utc::now() - chrono::Duration::days(days))
        .format("%Y-%m-%d")
        .to_string()
}
