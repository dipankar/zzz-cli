use axum::{
    extract::State,
    http::{header, StatusCode},
    response::IntoResponse,
};

use crate::server::state::AppState;

const ANALYTICS_JS: &str = include_str!("../../../analytics.js");

/// Serve the analytics.js tracking snippet
pub async fn serve_analytics_js(
    State(state): State<AppState>,
) -> impl IntoResponse {
    // The script uses data-endpoint attribute from the script tag,
    // so we serve it as-is. The endpoint is configured client-side.
    let _ = &state.config;
    let script = ANALYTICS_JS;

    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/javascript")],
        script,
    )
}
