use anyhow::Result;

use crate::client::collector::CollectorClient;
use crate::config::load_cli_config;
use crate::models::envelope::*;
use crate::models::scoring::{self, PageMetrics, ScoringWeights};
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

fn range_dates(range: &str) -> (String, String) {
    let days = range
        .strip_suffix('d')
        .and_then(|n| n.parse::<i64>().ok())
        .unwrap_or(30);
    let end = chrono::Utc::now();
    let start = end - chrono::Duration::days(days);
    (
        start.format("%Y-%m-%d").to_string(),
        end.format("%Y-%m-%d").to_string(),
    )
}

fn prev_range_dates(range: &str) -> (String, String) {
    let days = range
        .strip_suffix('d')
        .and_then(|n| n.parse::<i64>().ok())
        .unwrap_or(30);
    let end = chrono::Utc::now() - chrono::Duration::days(days);
    let start = end - chrono::Duration::days(days);
    (
        start.format("%Y-%m-%d").to_string(),
        end.format("%Y-%m-%d").to_string(),
    )
}

/// Top content ranked by composite score
pub async fn top_content(
    site: Option<&str>,
    range: &str,
    limit: usize,
    _compare: bool,
    format: OutputFormat,
) -> Result<()> {
    let (client, domain) = get_client(site)?;
    let (_range_start, _range_end) = range_dates(range);
    let start = std::time::Instant::now();

    let sql = format!(
        r#"
        WITH page_views AS (
            SELECT path, COUNT(*) AS views, COUNT(DISTINCT ip_hash) AS unique_visitors,
                   AVG(response_time_ms) AS avg_response_ms
            FROM request_logs
            WHERE site_id='{}' AND timestamp BETWEEN '{}' AND '{}'
              AND status_code=200 AND is_bot=false
            GROUP BY path
        ),
        engagement AS (
            SELECT page_path AS path,
                AVG(CASE WHEN event_type='time_on_page' AND json_extract_string(event_data,'$.final')='true'
                    THEN CAST(json_extract(event_data,'$.seconds') AS DOUBLE) END) AS avg_time_s,
                MAX(CASE WHEN event_type='scroll_depth'
                    THEN CAST(json_extract(event_data,'$.depth') AS DOUBLE) END) AS max_scroll_pct
            FROM engagement_events
            WHERE site_id='{}' AND timestamp BETWEEN '{}' AND '{}'
            GROUP BY page_path
        ),
        conversions AS (
            SELECT page_path AS path, COUNT(*) AS submissions
            FROM form_submissions
            WHERE site_id='{}' AND timestamp BETWEEN '{}' AND '{}'
            GROUP BY page_path
        )
        SELECT p.path, p.views, p.unique_visitors,
               COALESCE(e.avg_time_s,0) AS avg_time_on_page_s,
               COALESCE(e.max_scroll_pct,0) AS max_scroll_depth_pct,
               COALESCE(c.submissions,0) AS form_submissions,
               p.avg_response_ms
        FROM page_views p
        LEFT JOIN engagement e ON p.path=e.path
        LEFT JOIN conversions c ON p.path=c.path
        ORDER BY p.views DESC
        LIMIT {}
        "#,
        domain,
        range_dates(range).0,
        range_dates(range).1,
        domain,
        range_dates(range).0,
        range_dates(range).1,
        domain,
        range_dates(range).0,
        range_dates(range).1,
        limit
    );

    let data = client.sql(&sql, limit).await?;
    let elapsed = start.elapsed().as_millis() as u64;

    // Parse into PageMetrics and score
    let metrics: Vec<PageMetrics> = data
        .as_array()
        .unwrap_or(&vec![])
        .iter()
        .map(|row| PageMetrics {
            path: row["path"].as_str().unwrap_or("").to_string(),
            views: row["views"].as_f64().unwrap_or(0.0),
            unique_visitors: row["unique_visitors"].as_f64().unwrap_or(0.0),
            avg_time_on_page_s: row["avg_time_on_page_s"].as_f64().unwrap_or(0.0),
            max_scroll_depth_pct: row["max_scroll_depth_pct"].as_f64().unwrap_or(0.0),
            form_submissions: row["form_submissions"].as_f64().unwrap_or(0.0),
            extra: row.get("avg_response_ms").cloned().unwrap_or_default(),
        })
        .collect();

    let scored = scoring::score_pages(&metrics, &ScoringWeights::default());

    let envelope = ResponseEnvelope::new(
        "insights.top-content",
        Period::from_range(range),
        &scored,
    )
    .with_schema(vec![
        FieldMeta::new("path", "URL path", FieldUnit::Text),
        FieldMeta::new("views", "Total page views", FieldUnit::Count),
        FieldMeta::new("unique_visitors", "Unique visitors", FieldUnit::Count),
        FieldMeta::new("avg_time_on_page_s", "Average time on page", FieldUnit::Seconds),
        FieldMeta::new("max_scroll_depth_pct", "Maximum scroll depth reached", FieldUnit::Percentage),
        FieldMeta::new("form_submissions", "Form submissions from this page", FieldUnit::Count),
        FieldMeta::new("content_score", "Composite score 0-100 (views 25%, visitors 15%, time 25%, scroll 15%, conversions 20%)", FieldUnit::Score),
    ])
    .with_meta(ResponseMeta {
        total_rows: scored.len(),
        query_time_ms: elapsed,
        generated_at: chrono::Utc::now().to_rfc3339(),
        suggested_next: vec![
            "zzz insights underperforming --format json".into(),
            "zzz insights engagement --path <top-page> --format json".into(),
            "zzz insights crawl-health --format json".into(),
        ],
    });

    output::render_envelope(&envelope, format)?;
    Ok(())
}

/// Underperforming content (high views, low engagement)
pub async fn underperforming(
    site: Option<&str>,
    range: &str,
    limit: usize,
    format: OutputFormat,
) -> Result<()> {
    let (client, domain) = get_client(site)?;
    let (start_d, end_d) = range_dates(range);
    let start = std::time::Instant::now();

    let sql = format!(
        r#"
        WITH page_views AS (
            SELECT path, COUNT(*) AS views, COUNT(DISTINCT ip_hash) AS unique_visitors
            FROM request_logs
            WHERE site_id='{}' AND timestamp BETWEEN '{}' AND '{}'
              AND status_code=200 AND is_bot=false
            GROUP BY path HAVING COUNT(*) > 10
        ),
        engagement AS (
            SELECT page_path AS path,
                AVG(CASE WHEN event_type='time_on_page' AND json_extract_string(event_data,'$.final')='true'
                    THEN CAST(json_extract(event_data,'$.seconds') AS DOUBLE) END) AS avg_time_s,
                MAX(CASE WHEN event_type='scroll_depth'
                    THEN CAST(json_extract(event_data,'$.depth') AS DOUBLE) END) AS max_scroll_pct
            FROM engagement_events
            WHERE site_id='{}' AND timestamp BETWEEN '{}' AND '{}'
            GROUP BY page_path
        )
        SELECT p.path, p.views, p.unique_visitors,
               COALESCE(e.avg_time_s, 0) AS avg_time_on_page_s,
               COALESCE(e.max_scroll_pct, 0) AS max_scroll_depth_pct,
               CASE
                   WHEN COALESCE(e.avg_time_s, 0) < 15 THEN 'high_traffic_low_engagement'
                   WHEN COALESCE(e.max_scroll_pct, 0) < 25 THEN 'low_scroll_depth'
                   ELSE 'low_time_on_page'
               END AS diagnosis
        FROM page_views p
        LEFT JOIN engagement e ON p.path = e.path
        WHERE COALESCE(e.avg_time_s, 0) < 30 OR COALESCE(e.max_scroll_pct, 0) < 50
        ORDER BY p.views DESC
        LIMIT {}
        "#,
        domain, start_d, end_d, domain, start_d, end_d, limit
    );

    let data = client.sql(&sql, limit).await?;
    let elapsed = start.elapsed().as_millis() as u64;

    let envelope =
        ResponseEnvelope::new("insights.underperforming", Period::from_range(range), &data)
            .with_schema(vec![
                FieldMeta::new("path", "URL path", FieldUnit::Text),
                FieldMeta::new("views", "Total views (above average)", FieldUnit::Count),
                FieldMeta::new(
                    "avg_time_on_page_s",
                    "Average time on page",
                    FieldUnit::Seconds,
                ),
                FieldMeta::new(
                    "max_scroll_depth_pct",
                    "Max scroll depth",
                    FieldUnit::Percentage,
                ),
                FieldMeta::new(
                    "diagnosis",
                    "Issue type: high_traffic_low_engagement, low_scroll_depth, low_time_on_page",
                    FieldUnit::Text,
                ),
            ])
            .with_meta(ResponseMeta {
                total_rows: data.as_array().map(|a| a.len()).unwrap_or(0),
                query_time_ms: elapsed,
                generated_at: chrono::Utc::now().to_rfc3339(),
                suggested_next: vec![
                    "zzz insights engagement --path <page> --format json".into(),
                    "zzz insights top-content --format json".into(),
                ],
            });

    output::render_envelope(&envelope, format)?;
    Ok(())
}

/// Trending content
pub async fn trending(
    site: Option<&str>,
    range: &str,
    limit: usize,
    format: OutputFormat,
) -> Result<()> {
    trend_query(site, range, limit, format, true).await
}

/// Declining content
pub async fn declining(
    site: Option<&str>,
    range: &str,
    limit: usize,
    format: OutputFormat,
) -> Result<()> {
    trend_query(site, range, limit, format, false).await
}

async fn trend_query(
    site: Option<&str>,
    range: &str,
    limit: usize,
    format: OutputFormat,
    ascending: bool,
) -> Result<()> {
    let (client, domain) = get_client(site)?;
    let (cur_start, cur_end) = range_dates(range);
    let (prev_start, prev_end) = prev_range_dates(range);
    let start = std::time::Instant::now();

    let order = if ascending { "DESC" } else { "ASC" };
    let having = if ascending {
        ""
    } else {
        "HAVING views_change_pct < 0"
    };
    let cmd = if ascending {
        "insights.trending"
    } else {
        "insights.declining"
    };

    let sql = format!(
        r#"
        WITH current_period AS (
            SELECT path, COUNT(*) AS views, COUNT(DISTINCT ip_hash) AS unique_visitors
            FROM request_logs
            WHERE site_id='{}' AND timestamp BETWEEN '{}' AND '{}'
              AND status_code=200 AND is_bot=false
            GROUP BY path
        ),
        previous_period AS (
            SELECT path, COUNT(*) AS views, COUNT(DISTINCT ip_hash) AS unique_visitors
            FROM request_logs
            WHERE site_id='{}' AND timestamp BETWEEN '{}' AND '{}'
              AND status_code=200 AND is_bot=false
            GROUP BY path
        )
        SELECT
            COALESCE(c.path, p.path) AS path,
            COALESCE(c.views, 0) AS current_views,
            COALESCE(p.views, 0) AS previous_views,
            COALESCE(c.unique_visitors, 0) AS current_unique,
            COALESCE(p.unique_visitors, 0) AS previous_unique,
            CASE WHEN COALESCE(p.views,0) > 0
                 THEN ROUND((COALESCE(c.views,0) - p.views) * 100.0 / p.views, 1)
                 ELSE 100.0 END AS views_change_pct,
            CASE
                WHEN COALESCE(p.views,0) = 0 THEN 'new'
                WHEN (COALESCE(c.views,0) - COALESCE(p.views,0)) * 100.0 / NULLIF(p.views,0) > 200 THEN 'surging'
                WHEN (COALESCE(c.views,0) - COALESCE(p.views,0)) * 100.0 / NULLIF(p.views,0) > 50 THEN 'growing'
                WHEN (COALESCE(c.views,0) - COALESCE(p.views,0)) * 100.0 / NULLIF(p.views,0) > -10 THEN 'stable'
                WHEN (COALESCE(c.views,0) - COALESCE(p.views,0)) * 100.0 / NULLIF(p.views,0) > -50 THEN 'declining'
                ELSE 'dropping'
            END AS trend
        FROM current_period c
        FULL OUTER JOIN previous_period p ON c.path = p.path
        {}
        ORDER BY views_change_pct {}
        LIMIT {}
        "#,
        domain, cur_start, cur_end, domain, prev_start, prev_end, having, order, limit
    );

    let data = client.sql(&sql, limit).await?;
    let elapsed = start.elapsed().as_millis() as u64;

    let envelope = ResponseEnvelope::new(cmd, Period::from_range(range), &data)
        .with_schema(vec![
            FieldMeta::new("path", "URL path", FieldUnit::Text),
            FieldMeta::new("current_views", "Views in current period", FieldUnit::Count),
            FieldMeta::new(
                "previous_views",
                "Views in previous period",
                FieldUnit::Count,
            ),
            FieldMeta::new(
                "views_change_pct",
                "Percent change in views",
                FieldUnit::Percentage,
            ),
            FieldMeta::new(
                "trend",
                "Trend label: surging, growing, stable, declining, dropping, new",
                FieldUnit::Text,
            ),
        ])
        .with_meta(ResponseMeta {
            total_rows: data.as_array().map(|a| a.len()).unwrap_or(0),
            query_time_ms: elapsed,
            generated_at: chrono::Utc::now().to_rfc3339(),
            suggested_next: vec![
                "zzz insights engagement --path <page> --format json".into(),
                "zzz insights top-content --format json".into(),
            ],
        });

    output::render_envelope(&envelope, format)?;
    Ok(())
}

/// Engagement analysis per page
pub async fn engagement(
    site: Option<&str>,
    range: &str,
    limit: usize,
    path: Option<&str>,
    format: OutputFormat,
) -> Result<()> {
    let (client, domain) = get_client(site)?;
    let (start_d, end_d) = range_dates(range);
    let start = std::time::Instant::now();

    let path_filter = path
        .map(|p| format!("AND e.page_path = '{}'", p.replace('\'', "''")))
        .unwrap_or_default();

    let sql = format!(
        r#"
        SELECT
            e.page_path AS path,
            COUNT(DISTINCT e.session_id) AS sessions,
            AVG(CASE WHEN e.event_type='time_on_page' AND json_extract_string(e.event_data,'$.final')='true'
                THEN CAST(json_extract(e.event_data,'$.seconds') AS DOUBLE) END) AS avg_time_on_page_s,
            MAX(CASE WHEN e.event_type='scroll_depth'
                THEN CAST(json_extract(e.event_data,'$.depth') AS DOUBLE) END) AS max_scroll_depth_pct,
            COUNT(CASE WHEN e.event_type='link_click' THEN 1 END) AS internal_clicks,
            COUNT(CASE WHEN e.event_type='external_click' THEN 1 END) AS external_clicks,
            COUNT(CASE WHEN e.event_type='scroll_depth'
                AND CAST(json_extract(e.event_data,'$.depth') AS DOUBLE) >= 75 THEN 1 END) AS deep_readers
        FROM engagement_events e
        WHERE e.site_id='{}' AND e.timestamp BETWEEN '{}' AND '{}' {}
        GROUP BY e.page_path
        ORDER BY sessions DESC
        LIMIT {}
        "#,
        domain, start_d, end_d, path_filter, limit
    );

    let data = client.sql(&sql, limit).await?;
    let elapsed = start.elapsed().as_millis() as u64;

    let envelope = ResponseEnvelope::new("insights.engagement", Period::from_range(range), &data)
        .with_schema(vec![
            FieldMeta::new("path", "URL path", FieldUnit::Text),
            FieldMeta::new("sessions", "Unique sessions", FieldUnit::Count),
            FieldMeta::new(
                "avg_time_on_page_s",
                "Average time on page",
                FieldUnit::Seconds,
            ),
            FieldMeta::new(
                "max_scroll_depth_pct",
                "Max scroll depth reached",
                FieldUnit::Percentage,
            ),
            FieldMeta::new("internal_clicks", "Internal link clicks", FieldUnit::Count),
            FieldMeta::new("external_clicks", "External link clicks", FieldUnit::Count),
            FieldMeta::new(
                "deep_readers",
                "Users who scrolled >= 75%",
                FieldUnit::Count,
            ),
        ])
        .with_meta(ResponseMeta {
            total_rows: data.as_array().map(|a| a.len()).unwrap_or(0),
            query_time_ms: elapsed,
            generated_at: chrono::Utc::now().to_rfc3339(),
            suggested_next: vec![
                "zzz insights top-content --format json".into(),
                "zzz insights sources --format json".into(),
            ],
        });

    output::render_envelope(&envelope, format)?;
    Ok(())
}

/// Traffic sources ranked by engagement quality
pub async fn sources(
    site: Option<&str>,
    range: &str,
    limit: usize,
    format: OutputFormat,
) -> Result<()> {
    let (client, domain) = get_client(site)?;
    let (start_d, end_d) = range_dates(range);
    let start = std::time::Instant::now();

    let sql = format!(
        r#"
        SELECT
            referrer_domain AS source,
            COUNT(*) AS visits,
            COUNT(DISTINCT ip_hash) AS unique_visitors,
            AVG(response_time_ms) AS avg_response_ms
        FROM request_logs
        WHERE site_id='{}' AND timestamp BETWEEN '{}' AND '{}'
          AND status_code=200 AND is_bot=false AND referrer_domain IS NOT NULL
        GROUP BY referrer_domain
        ORDER BY visits DESC
        LIMIT {}
        "#,
        domain, start_d, end_d, limit
    );

    let data = client.sql(&sql, limit).await?;
    let elapsed = start.elapsed().as_millis() as u64;

    let envelope = ResponseEnvelope::new("insights.sources", Period::from_range(range), &data)
        .with_schema(vec![
            FieldMeta::new("source", "Referring domain", FieldUnit::Text),
            FieldMeta::new("visits", "Total visits from this source", FieldUnit::Count),
            FieldMeta::new(
                "unique_visitors",
                "Unique visitors from this source",
                FieldUnit::Count,
            ),
        ])
        .with_meta(ResponseMeta {
            total_rows: data.as_array().map(|a| a.len()).unwrap_or(0),
            query_time_ms: elapsed,
            generated_at: chrono::Utc::now().to_rfc3339(),
            suggested_next: vec!["zzz insights top-content --format json".into()],
        });

    output::render_envelope(&envelope, format)?;
    Ok(())
}

/// Conversion analysis
pub async fn conversions(
    site: Option<&str>,
    range: &str,
    limit: usize,
    format: OutputFormat,
) -> Result<()> {
    let (client, domain) = get_client(site)?;
    let (start_d, end_d) = range_dates(range);
    let start = std::time::Instant::now();

    let sql = format!(
        r#"
        SELECT
            r.path,
            COUNT(DISTINCT r.ip_hash) AS visitors,
            COUNT(DISTINCT f.id) AS submissions,
            ROUND(COUNT(DISTINCT f.id) * 100.0 / NULLIF(COUNT(DISTINCT r.ip_hash), 0), 2) AS conversion_rate_pct,
            STRING_AGG(DISTINCT f.form_id, ', ') AS form_ids
        FROM request_logs r
        LEFT JOIN form_submissions f ON r.path = f.page_path AND r.site_id = f.site_id
            AND f.timestamp BETWEEN '{}' AND '{}'
        WHERE r.site_id='{}' AND r.timestamp BETWEEN '{}' AND '{}'
          AND r.status_code=200 AND r.is_bot=false
        GROUP BY r.path
        HAVING COUNT(DISTINCT f.id) > 0
        ORDER BY submissions DESC
        LIMIT {}
        "#,
        start_d, end_d, domain, start_d, end_d, limit
    );

    let data = client.sql(&sql, limit).await?;
    let elapsed = start.elapsed().as_millis() as u64;

    let envelope = ResponseEnvelope::new("insights.conversions", Period::from_range(range), &data)
        .with_schema(vec![
            FieldMeta::new("path", "Page URL path", FieldUnit::Text),
            FieldMeta::new("visitors", "Unique visitors to this page", FieldUnit::Count),
            FieldMeta::new(
                "submissions",
                "Form submissions from this page",
                FieldUnit::Count,
            ),
            FieldMeta::new(
                "conversion_rate_pct",
                "Conversion rate (submissions/visitors)",
                FieldUnit::Percentage,
            ),
            FieldMeta::new("form_ids", "Forms on this page", FieldUnit::Text),
        ])
        .with_meta(ResponseMeta {
            total_rows: data.as_array().map(|a| a.len()).unwrap_or(0),
            query_time_ms: elapsed,
            generated_at: chrono::Utc::now().to_rfc3339(),
            suggested_next: vec!["zzz insights engagement --path <page> --format json".into()],
        });

    output::render_envelope(&envelope, format)?;
    Ok(())
}

/// Crawl health -- correlates crawler activity with content performance
pub async fn crawl_health(
    site: Option<&str>,
    range: &str,
    limit: usize,
    format: OutputFormat,
) -> Result<()> {
    let (client, domain) = get_client(site)?;
    let (start_d, end_d) = range_dates(range);
    let start = std::time::Instant::now();

    let sql = format!(
        r#"
        WITH crawl_stats AS (
            SELECT path,
                COUNT(*) AS crawl_count,
                COUNT(CASE WHEN user_agent LIKE '%Googlebot%' THEN 1 END) AS google_crawls,
                COUNT(CASE WHEN user_agent LIKE '%bingbot%' OR user_agent LIKE '%msnbot%' THEN 1 END) AS bing_crawls,
                AVG(response_time_ms) AS avg_crawl_response_ms,
                SUM(response_size_bytes) AS total_bytes_served,
                COUNT(CASE WHEN status_code >= 400 THEN 1 END) AS error_count
            FROM request_logs
            WHERE is_bot = true AND site_id='{}'
              AND timestamp BETWEEN '{}' AND '{}'
            GROUP BY path
        ),
        page_stats AS (
            SELECT path, COUNT(*) AS views, COUNT(DISTINCT ip_hash) AS unique_visitors
            FROM request_logs
            WHERE is_bot = false AND site_id='{}'
              AND timestamp BETWEEN '{}' AND '{}'
              AND status_code = 200
            GROUP BY path
        )
        SELECT
            COALESCE(c.path, p.path) AS path,
            COALESCE(c.crawl_count, 0) AS crawl_count,
            COALESCE(c.google_crawls, 0) AS google_crawls,
            COALESCE(c.bing_crawls, 0) AS bing_crawls,
            COALESCE(c.avg_crawl_response_ms, 0) AS avg_crawl_response_ms,
            COALESCE(c.total_bytes_served, 0) AS total_bytes_served,
            COALESCE(c.error_count, 0) AS crawl_errors,
            COALESCE(p.views, 0) AS human_views,
            COALESCE(p.unique_visitors, 0) AS human_unique,
            CASE
                WHEN c.crawl_count IS NULL AND COALESCE(p.views,0) > 0 THEN 'not_crawled'
                WHEN COALESCE(c.error_count,0) > 0 THEN 'crawl_errors'
                WHEN COALESCE(c.crawl_count,0) > 0 AND COALESCE(p.views,0) = 0 THEN 'wasted_crawl_budget'
                WHEN COALESCE(c.avg_crawl_response_ms,0) > 1000 THEN 'slow_for_crawlers'
                ELSE 'healthy'
            END AS crawl_status
        FROM crawl_stats c
        FULL OUTER JOIN page_stats p ON c.path = p.path
        ORDER BY crawl_count DESC NULLS LAST
        LIMIT {}
        "#,
        domain, start_d, end_d, domain, start_d, end_d, limit
    );

    let data = client.sql(&sql, limit).await?;
    let elapsed = start.elapsed().as_millis() as u64;

    let envelope = ResponseEnvelope::new("insights.crawl-health", Period::from_range(range), &data)
        .with_schema(vec![
            FieldMeta::new("path", "URL path", FieldUnit::Text),
            FieldMeta::new("crawl_count", "Total bot crawls", FieldUnit::Count),
            FieldMeta::new("google_crawls", "Googlebot crawls", FieldUnit::Count),
            FieldMeta::new("bing_crawls", "Bingbot crawls", FieldUnit::Count),
            FieldMeta::new("avg_crawl_response_ms", "Avg response time for crawlers", FieldUnit::Milliseconds),
            FieldMeta::new("total_bytes_served", "Total bytes served to crawlers", FieldUnit::Bytes),
            FieldMeta::new("crawl_errors", "Crawler requests returning 4xx/5xx", FieldUnit::Count),
            FieldMeta::new("human_views", "Human page views", FieldUnit::Count),
            FieldMeta::new("crawl_status", "Health: healthy, not_crawled, crawl_errors, wasted_crawl_budget, slow_for_crawlers", FieldUnit::Text),
        ])
        .with_meta(ResponseMeta {
            total_rows: data.as_array().map(|a| a.len()).unwrap_or(0),
            query_time_ms: elapsed,
            generated_at: chrono::Utc::now().to_rfc3339(),
            suggested_next: vec![
                "zzz insights top-content --format json".into(),
                "zzz insights underperforming --format json".into(),
            ],
        });

    output::render_envelope(&envelope, format)?;
    Ok(())
}

/// Period comparison
pub async fn compare(
    site: Option<&str>,
    current: &str,
    previous: &str,
    limit: usize,
    format: OutputFormat,
) -> Result<()> {
    let (client, domain) = get_client(site)?;

    let (cur_start, cur_end) = parse_period(current);
    let (prev_start, prev_end) = parse_period(previous);
    let start = std::time::Instant::now();

    let sql = format!(
        r#"
        WITH current_period AS (
            SELECT path, COUNT(*) AS views, COUNT(DISTINCT ip_hash) AS unique_visitors
            FROM request_logs
            WHERE site_id='{}' AND timestamp BETWEEN '{}' AND '{}'
              AND status_code=200 AND is_bot=false
            GROUP BY path
        ),
        previous_period AS (
            SELECT path, COUNT(*) AS views, COUNT(DISTINCT ip_hash) AS unique_visitors
            FROM request_logs
            WHERE site_id='{}' AND timestamp BETWEEN '{}' AND '{}'
              AND status_code=200 AND is_bot=false
            GROUP BY path
        )
        SELECT
            COALESCE(c.path, p.path) AS path,
            COALESCE(c.views, 0) AS current_views,
            COALESCE(p.views, 0) AS previous_views,
            COALESCE(c.unique_visitors, 0) AS current_unique,
            COALESCE(p.unique_visitors, 0) AS previous_unique,
            COALESCE(c.views,0) - COALESCE(p.views,0) AS views_change,
            CASE WHEN COALESCE(p.views,0) > 0
                 THEN ROUND((COALESCE(c.views,0) - p.views) * 100.0 / p.views, 1)
                 ELSE NULL END AS views_change_pct
        FROM current_period c
        FULL OUTER JOIN previous_period p ON c.path = p.path
        ORDER BY COALESCE(c.views,0) DESC
        LIMIT {}
        "#,
        domain, cur_start, cur_end, domain, prev_start, prev_end, limit
    );

    let data = client.sql(&sql, limit).await?;
    let elapsed = start.elapsed().as_millis() as u64;

    let envelope = ResponseEnvelope::new(
        "insights.compare",
        Period {
            start: cur_start,
            end: cur_end,
            label: format!("{} vs {}", current, previous),
        },
        &data,
    )
    .with_schema(vec![
        FieldMeta::new("path", "URL path", FieldUnit::Text),
        FieldMeta::new("current_views", "Views in current period", FieldUnit::Count),
        FieldMeta::new(
            "previous_views",
            "Views in previous period",
            FieldUnit::Count,
        ),
        FieldMeta::new("views_change", "Absolute change in views", FieldUnit::Count),
        FieldMeta::new(
            "views_change_pct",
            "Percent change in views",
            FieldUnit::Percentage,
        ),
    ])
    .with_meta(ResponseMeta {
        total_rows: data.as_array().map(|a| a.len()).unwrap_or(0),
        query_time_ms: elapsed,
        generated_at: chrono::Utc::now().to_rfc3339(),
        suggested_next: vec!["zzz insights trending --format json".into()],
    });

    output::render_envelope(&envelope, format)?;
    Ok(())
}

fn parse_period(period: &str) -> (String, String) {
    if period.contains("..") {
        let parts: Vec<&str> = period.splitn(2, "..").collect();
        (
            parts[0].to_string(),
            parts.get(1).unwrap_or(&"").to_string(),
        )
    } else {
        range_dates(period)
    }
}
