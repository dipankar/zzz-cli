use axum::{Json, extract::State};
use chrono::Utc;

use crate::server::state::AppState;

/// Health check
pub async fn health(State(state): State<AppState>) -> Json<serde_json::Value> {
    let stats = state.analytics_db.stats().ok();
    Json(serde_json::json!({
        "status": "ok",
        "timestamp": Utc::now().to_rfc3339(),
        "stats": stats,
    }))
}

/// List tracked sites
pub async fn list_sites(State(state): State<AppState>) -> Json<serde_json::Value> {
    let sites = state.analytics_db.list_sites().unwrap_or_default();
    Json(serde_json::json!({
        "sites": sites,
    }))
}
