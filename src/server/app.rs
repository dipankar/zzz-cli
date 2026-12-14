use axum::{
    Router,
    extract::DefaultBodyLimit,
    middleware,
    routing::{get, post},
};
use tower_http::{compression::CompressionLayer, trace::TraceLayer};

use super::middleware::cors::build_cors_layer;
use super::routes;
use super::state::AppState;
use super::validate::MAX_INGEST_BODY_BYTES;

/// Create the Axum collector application
pub fn create_app(state: AppState) -> Router {
    let cors_layer = build_cors_layer(&state.config.cors);

    // Public ingestion endpoints (bounded body size; optionally behind an API key)
    let mut ingest = Router::new()
        .route(
            "/api/analytics/pageview",
            post(routes::ingest::record_pageview),
        )
        .route("/api/analytics/event", post(routes::ingest::record_event))
        .route("/api/forms/{form_id}", post(routes::ingest::submit_form))
        .layer(DefaultBodyLimit::max(MAX_INGEST_BODY_BYTES));
    if state.config.auth.ingest_requires_auth {
        ingest = ingest.layer(middleware::from_fn_with_state(
            state.clone(),
            super::middleware::auth::require_api_key,
        ));
    }

    Router::new()
        .merge(ingest)
        // Serve analytics.js snippet
        .route("/analytics.js", get(routes::snippet::serve_analytics_js))
        // Authenticated API
        .nest("/api/v1", authenticated_routes(state.clone()))
        // Request logging middleware
        .layer(middleware::from_fn_with_state(
            state.clone(),
            super::middleware::logging::log_request,
        ))
        .layer(CompressionLayer::new())
        .layer(cors_layer)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

fn authenticated_routes(state: AppState) -> Router<AppState> {
    Router::new()
        // Analytics queries
        .route(
            "/analytics/overview",
            get(routes::query::analytics_overview),
        )
        .route("/analytics/query", post(routes::query::analytics_query))
        .route("/analytics/sql", post(routes::query::analytics_sql))
        .route("/analytics/realtime", get(routes::realtime::realtime))
        // Forms
        .route("/forms", get(routes::query::list_forms))
        .route("/forms/{form_id}", get(routes::query::get_form_submissions))
        // Insights
        .route("/insights/top-content", get(routes::insights::top_content))
        .route(
            "/insights/crawl-health",
            get(routes::insights::crawl_health),
        )
        // Schema introspection
        .route("/schema/dimensions", get(routes::schema::dimensions))
        .route("/schema/metrics", get(routes::schema::metrics))
        .route("/schema/tables", get(routes::schema::tables))
        .route("/schema/commands", get(routes::schema::commands))
        // Data lifecycle
        .route("/data/status", get(routes::lifecycle::data_status))
        .route("/data/compact", post(routes::lifecycle::compact))
        .route("/data/erase", post(routes::lifecycle::erase_data))
        // Health & meta
        .route("/health", get(routes::health::health))
        .route("/sites", get(routes::health::list_sites))
        .layer(middleware::from_fn_with_state(
            state,
            super::middleware::auth::require_api_key,
        ))
}
