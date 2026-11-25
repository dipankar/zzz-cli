use axum::{
    extract::{Query, State},
    http::{header, StatusCode},
    response::IntoResponse,
};
use serde::Deserialize;

use crate::server::state::AppState;

const ANALYTICS_JS: &str = include_str!("../../../analytics.js");

#[derive(Debug, Deserialize)]
pub struct SnippetParams {
    /// Override default consent mode
    pub mode: Option<String>,
}

/// Serve the analytics.js tracking snippet
/// Supports ?mode=strict|notice|exempt to override the default consent mode
pub async fn serve_analytics_js(
    State(state): State<AppState>,
    Query(params): Query<SnippetParams>,
) -> impl IntoResponse {
    let mode = params
        .mode
        .unwrap_or_else(|| state.config.consent.mode.clone());

    // Inject the server's consent mode as the default
    let script = ANALYTICS_JS.replace(
        "|| 'exempt'",
        &format!("|| '{}'", mode),
    );

    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/javascript"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        script,
    )
}
