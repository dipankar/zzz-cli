use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use serde::Deserialize;

use crate::server::state::AppState;

#[derive(Debug, Deserialize)]
pub struct InsightParams {
    #[serde(default = "default_range")]
    pub range: String,
    pub site_id: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: usize,
    pub path: Option<String>,
}

fn default_range() -> String {
    "30d".to_string()
}

fn default_limit() -> usize {
    20
}

/// Top content endpoint (server-side, for direct DB access)
pub async fn top_content(
    State(state): State<AppState>,
    Query(params): Query<InsightParams>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let site_id = params.site_id.as_deref().unwrap_or("*");
    let (start, end) = parse_range(&params.range);

    let sql = format!(
        r#"
        WITH page_views AS (
            SELECT path, COUNT(*) AS views, COUNT(DISTINCT ip_hash) AS unique_visitors
            FROM request_logs
            WHERE {} AND timestamp BETWEEN '{}' AND '{}'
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
            WHERE {} AND timestamp BETWEEN '{}' AND '{}'
            GROUP BY page_path
        )
        SELECT p.path, p.views, p.unique_visitors,
               COALESCE(e.avg_time_s,0) AS avg_time_on_page_s,
               COALESCE(e.max_scroll_pct,0) AS max_scroll_depth_pct
        FROM page_views p
        LEFT JOIN engagement e ON p.path=e.path
        ORDER BY p.views DESC
        LIMIT {}
        "#,
        site_filter(site_id),
        start,
        end,
        site_filter(site_id),
        start,
        end,
        params.limit
    );

    let repo = state.analytics_db.repository();
    match repo.query(&sql, params.limit) {
        Ok(rows) => Ok(Json(serde_json::json!({
            "command": "insights.top-content",
            "data": rows,
            "total_rows": rows.len(),
        }))),
        Err(e) => {
            tracing::error!("Insights error: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// Crawl health endpoint
pub async fn crawl_health(
    State(state): State<AppState>,
    Query(params): Query<InsightParams>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let site_id = params.site_id.as_deref().unwrap_or("*");
    let (start, end) = parse_range(&params.range);

    let sql = format!(
        r#"
        WITH crawl_stats AS (
            SELECT path, COUNT(*) AS crawl_count,
                COUNT(CASE WHEN user_agent LIKE '%Googlebot%' THEN 1 END) AS google_crawls,
                COUNT(CASE WHEN user_agent LIKE '%bingbot%' THEN 1 END) AS bing_crawls,
                COUNT(CASE WHEN status_code >= 400 THEN 1 END) AS error_count
            FROM request_logs
            WHERE is_bot=true AND {} AND timestamp BETWEEN '{}' AND '{}'
            GROUP BY path
        ),
        page_stats AS (
            SELECT path, COUNT(*) AS views
            FROM request_logs
            WHERE is_bot=false AND {} AND timestamp BETWEEN '{}' AND '{}' AND status_code=200
            GROUP BY path
        )
        SELECT COALESCE(c.path,p.path) AS path,
            COALESCE(c.crawl_count,0) AS crawl_count,
            COALESCE(c.google_crawls,0) AS google_crawls,
            COALESCE(c.bing_crawls,0) AS bing_crawls,
            COALESCE(c.error_count,0) AS crawl_errors,
            COALESCE(p.views,0) AS human_views,
            CASE
                WHEN c.crawl_count IS NULL AND COALESCE(p.views,0)>0 THEN 'not_crawled'
                WHEN COALESCE(c.error_count,0)>0 THEN 'crawl_errors'
                WHEN COALESCE(c.crawl_count,0)>0 AND COALESCE(p.views,0)=0 THEN 'wasted_crawl_budget'
                ELSE 'healthy'
            END AS crawl_status
        FROM crawl_stats c
        FULL OUTER JOIN page_stats p ON c.path=p.path
        ORDER BY crawl_count DESC NULLS LAST
        LIMIT {}
        "#,
        site_filter(site_id),
        start,
        end,
        site_filter(site_id),
        start,
        end,
        params.limit
    );

    let repo = state.analytics_db.repository();
    match repo.query(&sql, params.limit) {
        Ok(rows) => Ok(Json(serde_json::json!({
            "command": "insights.crawl-health",
            "data": rows,
            "total_rows": rows.len(),
        }))),
        Err(e) => {
            tracing::error!("Crawl health error: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

fn site_filter(site_id: &str) -> String {
    if site_id == "*" {
        "1=1".to_string()
    } else {
        format!("site_id = '{}'", site_id.replace('\'', "''"))
    }
}

fn parse_range(range: &str) -> (String, String) {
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
