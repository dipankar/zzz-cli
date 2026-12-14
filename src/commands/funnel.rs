use anyhow::Result;

use crate::client::collector::CollectorClient;
use crate::config::{load_cli_config, save_cli_config};
use crate::models::envelope::*;
use crate::models::site::{FunnelConfig, OutputFormat};
use crate::output;

fn get_client(site_alias: Option<&str>) -> Result<(CollectorClient, String, String)> {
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
    Ok((CollectorClient::new(site), site.domain.clone(), alias))
}

/// Create a saved funnel
pub async fn create(name: &str, steps: &[String], site_alias: Option<&str>) -> Result<()> {
    let mut config = load_cli_config()?;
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
        .get_mut(&alias)
        .ok_or_else(|| crate::error::ZzzError::NotFound(format!("Site '{}' not found", alias)))?;

    site.funnels.insert(
        name.to_string(),
        FunnelConfig {
            name: name.to_string(),
            steps: steps.to_vec(),
        },
    );

    save_cli_config(&config)?;
    eprintln!("Funnel '{}' created with {} steps", name, steps.len());
    for (i, step) in steps.iter().enumerate() {
        eprintln!("  {}. {}", i + 1, step);
    }
    Ok(())
}

/// List saved funnels
pub async fn list(site_alias: Option<&str>, format: OutputFormat) -> Result<()> {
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

    let funnels: Vec<serde_json::Value> = site
        .funnels
        .iter()
        .map(|(key, f)| {
            serde_json::json!({
                "id": key,
                "name": f.name,
                "steps": f.steps.join(" → "),
                "step_count": f.steps.len(),
            })
        })
        .collect();

    output::render(&funnels, format)?;
    Ok(())
}

/// Run a saved funnel with sequential analysis
pub async fn run(
    name: &str,
    range: &str,
    site_alias: Option<&str>,
    format: OutputFormat,
) -> Result<()> {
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

    let funnel = site.funnels.get(name).ok_or_else(|| {
        crate::error::ZzzError::NotFound(format!(
            "Funnel '{}' not found. Run `zzz funnel list` to see available funnels.",
            name
        ))
    })?;

    let client = CollectorClient::new(site);
    run_sequential_funnel(&client, &site.domain, &funnel.steps, range, format).await
}

/// Delete a saved funnel
pub async fn delete(name: &str, site_alias: Option<&str>) -> Result<()> {
    let mut config = load_cli_config()?;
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
        .get_mut(&alias)
        .ok_or_else(|| crate::error::ZzzError::NotFound(format!("Site '{}' not found", alias)))?;

    if site.funnels.remove(name).is_some() {
        save_cli_config(&config)?;
        eprintln!("Funnel '{}' deleted", name);
    } else {
        return Err(
            crate::error::ZzzError::NotFound(format!("Funnel '{}' not found", name)).into(),
        );
    }
    Ok(())
}

/// Run sequential funnel analysis against the collector
pub async fn run_sequential_funnel(
    client: &CollectorClient,
    domain: &str,
    steps: &[String],
    range: &str,
    format: OutputFormat,
) -> Result<()> {
    if steps.is_empty() {
        return Err(
            crate::error::ZzzError::Usage("Funnel must have at least one step".into()).into(),
        );
    }

    let start = std::time::Instant::now();
    let days = range
        .strip_suffix('d')
        .and_then(|n| n.parse::<i64>().ok())
        .unwrap_or(30);
    let end_date = chrono::Utc::now();
    let start_date = end_date - chrono::Duration::days(days);
    let start_str = start_date.format("%Y-%m-%d").to_string();
    let end_str = end_date.format("%Y-%m-%d").to_string();

    // Build sequential funnel SQL using CTEs
    let sql = build_sequential_funnel_sql(steps, domain, &start_str, &end_str);
    let data = client.sql(&sql, steps.len()).await?;
    let elapsed = start.elapsed().as_millis() as u64;

    // Parse results and compute conversion/drop-off rates
    let rows = data.as_array().cloned().unwrap_or_default();
    let mut funnel_data: Vec<serde_json::Value> = Vec::new();
    let first_count = rows
        .first()
        .and_then(|r| r.get("sessions").and_then(|v| v.as_i64()))
        .unwrap_or(0) as f64;

    for (i, row) in rows.iter().enumerate() {
        let sessions = row.get("sessions").and_then(|v| v.as_i64()).unwrap_or(0) as f64;
        let prev_sessions = if i > 0 {
            rows[i - 1]
                .get("sessions")
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as f64
        } else {
            sessions
        };

        let conversion_pct = if prev_sessions > 0.0 {
            (sessions / prev_sessions * 100.0 * 10.0).round() / 10.0
        } else {
            0.0
        };
        let drop_off_pct = (100.0 - conversion_pct).max(0.0);

        funnel_data.push(serde_json::json!({
            "step": steps[i],
            "step_number": i + 1,
            "sessions": sessions as i64,
            "conversion_pct": conversion_pct,
            "drop_off_pct": drop_off_pct,
        }));
    }

    let total_conversion = if first_count > 0.0 && !rows.is_empty() {
        let last = rows
            .last()
            .and_then(|r| r.get("sessions").and_then(|v| v.as_i64()))
            .unwrap_or(0) as f64;
        (last / first_count * 100.0 * 10.0).round() / 10.0
    } else {
        0.0
    };

    let envelope = ResponseEnvelope::new("funnel.run", Period::from_range(range), &funnel_data)
        .with_schema(vec![
            FieldMeta::new("step", "Page path for this funnel step", FieldUnit::Text),
            FieldMeta::new("step_number", "Step position (1-based)", FieldUnit::Count),
            FieldMeta::new(
                "sessions",
                "Sessions reaching this step (sequential)",
                FieldUnit::Count,
            ),
            FieldMeta::new(
                "conversion_pct",
                "Conversion rate from previous step",
                FieldUnit::Percentage,
            ),
            FieldMeta::new(
                "drop_off_pct",
                "Drop-off rate from previous step",
                FieldUnit::Percentage,
            ),
        ])
        .with_meta(ResponseMeta {
            total_rows: funnel_data.len(),
            query_time_ms: elapsed,
            generated_at: chrono::Utc::now().to_rfc3339(),
            suggested_next: vec![
                format!(
                    "zzz insights engagement --path {} --format json",
                    steps.last().unwrap_or(&String::new())
                ),
                "zzz insights top-content --format json".into(),
            ],
        });

    output::render_envelope(&envelope, format)?;

    // Print total conversion in table mode
    if format == OutputFormat::Table {
        println!("\nTotal funnel conversion: {}%", total_conversion);
    }

    Ok(())
}

/// Build sequential funnel SQL using CTEs with temporal ordering
fn build_sequential_funnel_sql(steps: &[String], site_id: &str, start: &str, end: &str) -> String {
    let escaped_site = site_id.replace('\'', "''");
    let mut ctes = Vec::new();

    // Base CTE: get first visit per session per page
    ctes.push(format!(
        "step_events AS (\n\
         SELECT session_id, page_path, MIN(timestamp) AS first_visit\n\
         FROM engagement_events\n\
         WHERE site_id='{}' AND timestamp BETWEEN '{}' AND '{}'\n\
         AND event_type='pageview'\n\
         GROUP BY session_id, page_path\n\
         )",
        escaped_site, start, end
    ));

    // Step 1: all sessions that visited the first page
    let step1_path = steps[0].replace('\'', "''");
    ctes.push(format!(
        "step_1 AS (\n\
         SELECT DISTINCT session_id, first_visit AS step_time\n\
         FROM step_events WHERE page_path='{}'\n\
         )",
        step1_path
    ));

    // Steps 2..N: sessions from previous step that also visited this page AFTER
    for (i, step) in steps.iter().enumerate().skip(1) {
        let step_path = step.replace('\'', "''");
        let step_num = i + 1;
        let prev_num = i;
        ctes.push(format!(
            "step_{} AS (\n\
             SELECT DISTINCT se.session_id, se.first_visit AS step_time\n\
             FROM step_events se\n\
             INNER JOIN step_{} prev ON se.session_id = prev.session_id\n\
             WHERE se.page_path='{}' AND se.first_visit > prev.step_time\n\
             )",
            step_num, prev_num, step_path
        ));
    }

    // Final SELECT: union all step counts
    let mut selects = Vec::new();
    for i in 0..steps.len() {
        let step_num = i + 1;
        selects.push(format!(
            "SELECT {} AS step_number, COUNT(*) AS sessions FROM step_{}",
            step_num, step_num
        ));
    }

    format!(
        "WITH {} {} ORDER BY step_number",
        ctes.join(",\n"),
        selects.join("\nUNION ALL\n")
    )
}
