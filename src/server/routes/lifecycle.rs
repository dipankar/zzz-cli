use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use duckdb::params;
use serde::Deserialize;

use crate::db::lifecycle::LifecycleManager;
use crate::server::state::AppState;

#[derive(Debug, Deserialize)]
pub struct LifecycleParams {
    pub site_id: Option<String>,
}

/// Get data lifecycle status
pub async fn data_status(
    State(state): State<AppState>,
    Query(params): Query<LifecycleParams>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let manager = LifecycleManager::new(
        state.analytics_db.connection(),
        state.config.data.dir.clone(),
    );

    match manager.status(params.site_id.as_deref()) {
        Ok(status) => Ok(Json(serde_json::to_value(status).unwrap())),
        Err(e) => {
            tracing::error!("Lifecycle status error: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// Trigger compaction
pub async fn compact(State(state): State<AppState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let manager = LifecycleManager::new(
        state.analytics_db.connection(),
        state.config.data.dir.clone(),
    );

    match manager.compact() {
        Ok(result) => Ok(Json(serde_json::to_value(result).unwrap())),
        Err(e) => {
            tracing::error!("Compaction error: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct EraseRequest {
    pub ip_hash: Option<String>,
    pub session_id: Option<String>,
}

/// Erase data for GDPR right to erasure
pub async fn erase_data(
    State(state): State<AppState>,
    Json(req): Json<EraseRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let conn = state.analytics_db.connection();
    let conn = conn.lock().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut deleted = 0i64;

    if let Some(ref ip_hash) = req.ip_hash {
        deleted += conn
            .execute(
                "DELETE FROM request_logs WHERE ip_hash = ?",
                params![ip_hash],
            )
            .unwrap_or(0) as i64;
        deleted += conn
            .execute(
                "DELETE FROM form_submissions WHERE ip_hash = ?",
                params![ip_hash],
            )
            .unwrap_or(0) as i64;
        tracing::info!(
            "GDPR erasure: ip_hash={} rows_deleted={}",
            &ip_hash[..8.min(ip_hash.len())],
            deleted
        );
    }

    if let Some(ref session_id) = req.session_id {
        deleted += conn
            .execute(
                "DELETE FROM engagement_events WHERE session_id = ?",
                params![session_id],
            )
            .unwrap_or(0) as i64;
        deleted += conn
            .execute(
                "DELETE FROM form_submissions WHERE session_id = ?",
                params![session_id],
            )
            .unwrap_or(0) as i64;
        tracing::info!(
            "GDPR erasure: session_id={} rows_deleted={}",
            session_id,
            deleted
        );
    }

    Ok(Json(serde_json::json!({
        "status": "erased",
        "rows_deleted": deleted,
    })))
}
