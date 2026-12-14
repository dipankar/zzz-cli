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
    let sql = query_engine::build_query(&req).map_err(|e| {
        tracing::error!("Query build error: {}", e);
        StatusCode::BAD_REQUEST
    })?;

    let repo = state.analytics_db.repository();
    match repo.query(&sql, req.limit) {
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
