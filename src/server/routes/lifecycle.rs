use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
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
