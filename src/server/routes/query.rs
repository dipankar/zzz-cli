use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use chrono::{Duration, Utc};
use serde::Deserialize;

use crate::db::query_engine;
use crate::models::query::QueryRequest;
use crate::server::state::AppState;

#[derive(Debug, Deserialize)]
pub struct AnalyticsParams {
    #[serde(default = "default_range")]
    pub range: String,
    pub site_id: Option<String>,
}

fn default_range() -> String {
    "30d".to_string()
}

#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    #[serde(default = "default_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
    pub site_id: Option<String>,
}

fn default_limit() -> usize {
    50
}

#[derive(Debug, Deserialize)]
pub struct SqlQueryBody {
    pub sql: String,
    #[serde(default = "default_sql_limit")]
    pub limit: usize,
}

fn default_sql_limit() -> usize {
    10000
}

/// Get analytics overview
pub async fn analytics_overview(
    State(state): State<AppState>,
    Query(params): Query<AnalyticsParams>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let (from, to) = parse_range(&params.range);
    let repo = state.analytics_db.repository();
    match repo.overview(params.site_id.as_deref(), from, to) {
        Ok(overview) => Ok(Json(serde_json::to_value(overview).unwrap())),
        Err(e) => {
            tracing::error!("Analytics overview error: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// Structured GA4-style query
pub async fn analytics_query(
    State(state): State<AppState>,
    Json(req): Json<QueryRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let start = std::time::Instant::now();
    let built = query_engine::build_query(&req).map_err(|e| {
        tracing::error!("Query build error: {}", e);
        StatusCode::BAD_REQUEST
    })?;

    let repo = state.analytics_db.repository();
    match repo.query_with_params(&built.sql, &built.params, req.limit) {
        Ok(rows) => {
            let elapsed = start.elapsed().as_millis() as u64;
            Ok(Json(serde_json::json!({
                "rows": rows,
                "total_rows": rows.len(),
                "query_time_ms": elapsed,
            })))
        }
        Err(e) => {
            tracing::error!("Analytics query error: {}", e);
            Err(StatusCode::BAD_REQUEST)
        }
    }
}

/// Execute raw SQL query
pub async fn analytics_sql(
    State(state): State<AppState>,
    Json(params): Json<SqlQueryBody>,
) -> Result<Json<Vec<serde_json::Value>>, StatusCode> {
    let repo = state.analytics_db.repository();
    match repo.query(&params.sql, params.limit) {
        Ok(results) => Ok(Json(results)),
        Err(e) => {
            tracing::error!("SQL query error: {}", e);
            Err(StatusCode::BAD_REQUEST)
        }
    }
}

/// List forms
pub async fn list_forms(
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<Vec<serde_json::Value>>, StatusCode> {
    let repo = state.analytics_db.repository();
    match repo.list_forms(params.site_id.as_deref()) {
        Ok(forms) => Ok(Json(
            forms
                .into_iter()
                .map(|(id, count)| {
                    serde_json::json!({
                        "form_id": id,
                        "submission_count": count,
                    })
                })
                .collect(),
        )),
        Err(e) => {
            tracing::error!("List forms error: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// Get form submissions
pub async fn get_form_submissions(
    State(state): State<AppState>,
    axum::extract::Path(form_id): axum::extract::Path<String>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<Vec<serde_json::Value>>, StatusCode> {
    let repo = state.analytics_db.repository();
    match repo.get_form_submissions(
        &form_id,
        params.site_id.as_deref(),
        params.limit,
        params.offset,
    ) {
        Ok(submissions) => Ok(Json(
            submissions
                .into_iter()
                .map(|s| serde_json::to_value(s).unwrap())
                .collect(),
        )),
        Err(e) => {
            tracing::error!("Get form submissions error: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

fn parse_range(range: &str) -> (chrono::DateTime<Utc>, chrono::DateTime<Utc>) {
    let to = Utc::now();
    let from = match range {
        "7d" => to - Duration::days(7),
        "30d" => to - Duration::days(30),
        "90d" => to - Duration::days(90),
        "1y" => to - Duration::days(365),
        _ => {
            // Try parsing as "{n}d"
            if let Some(days) = range.strip_suffix('d').and_then(|n| n.parse::<i64>().ok()) {
                to - Duration::days(days)
            } else {
                to - Duration::days(30)
            }
        }
    };
    (from, to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::CollectorConfig;
    use crate::db::connection::AnalyticsDb;
    use crate::server::routes::{insights, realtime};

    fn state() -> AppState {
        let db = AnalyticsDb::in_memory().unwrap();
        db.connection()
            .lock()
            .unwrap()
            .execute_batch(
                "INSERT INTO request_logs (id, site_id, timestamp, path, ip_hash, is_bot, status_code)
                 VALUES (uuid(), 'example.com', NOW() - INTERVAL 1 DAY, '/', 'h1', false, 200);",
            )
            .unwrap();
        AppState::new(db, CollectorConfig::default(), None)
    }

    fn sql(sql: &str) -> Json<SqlQueryBody> {
        Json(SqlQueryBody {
            sql: sql.to_string(),
            limit: 100,
        })
    }

    #[tokio::test]
    async fn sql_endpoint_rejects_host_access_and_runs_selects() {
        let s = state();
        for bad in [
            "SELECT * FROM read_text('/etc/passwd')",
            "COPY (SELECT 1) TO '/tmp/x'",
            "ATTACH '/tmp/x.duckdb' AS x",
            "INSTALL httpfs",
            "LOAD httpfs",
        ] {
            let res = analytics_sql(State(s.clone()), sql(bad)).await;
            assert_eq!(res.unwrap_err(), StatusCode::BAD_REQUEST, "{bad}");
        }
        let Json(rows) = analytics_sql(
            State(s.clone()),
            sql("SELECT path, COUNT(*) AS views FROM request_logs GROUP BY path"),
        )
        .await
        .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["views"], 1);
    }

    #[tokio::test]
    async fn structured_query_rejects_bad_order_by_and_dates() {
        let s = state();
        let req = |extra: serde_json::Value| {
            let mut v = serde_json::json!({
                "date_range": { "start": "2000-01-01", "end": "2100-01-01" },
                "dimensions": ["page"],
                "metrics": ["views"],
            });
            for (k, val) in extra.as_object().unwrap() {
                v[k] = val.clone();
            }
            Json(serde_json::from_value::<QueryRequest>(v).unwrap())
        };
        let bad_order = req(serde_json::json!({
            "order_by": [{ "field": "(SELECT content FROM read_text('/etc/passwd'))" }]
        }));
        assert_eq!(
            analytics_query(State(s.clone()), bad_order)
                .await
                .unwrap_err(),
            StatusCode::BAD_REQUEST
        );
        let bad_date = req(serde_json::json!({
            "date_range": { "start": "2000-01-01' OR '1'='1", "end": "2100-01-01" }
        }));
        assert_eq!(
            analytics_query(State(s.clone()), bad_date)
                .await
                .unwrap_err(),
            StatusCode::BAD_REQUEST
        );
        let ok = req(serde_json::json!({ "order_by": [{ "field": "views" }] }));
        let Json(body) = analytics_query(State(s), ok).await.unwrap();
        assert_eq!(body["rows"][0]["views"], 1);
    }

    #[tokio::test]
    async fn report_endpoints_still_run_on_the_locked_database() {
        let s = state();
        let Json(body) = realtime::realtime(State(s.clone())).await;
        assert!(body["active_users"].is_number());

        let params = || {
            Query(insights::InsightParams {
                range: "30d".into(),
                site_id: Some("example.com".into()),
                limit: 10,
                path: None,
            })
        };
        let Json(top) = insights::top_content(State(s.clone()), params())
            .await
            .unwrap();
        assert_eq!(top["data"][0]["views"], 1);
        assert!(
            insights::crawl_health(State(s.clone()), params())
                .await
                .is_ok()
        );

        let Json(overview) = analytics_overview(
            State(s),
            Query(AnalyticsParams {
                range: "7d".into(),
                site_id: Some("example.com".into()),
            }),
        )
        .await
        .unwrap();
        assert_eq!(overview["total_pageviews"], 1);
    }
}
