use std::path::PathBuf;

use anyhow::Result;

use crate::config::load_collector_config;
use crate::db::connection::AnalyticsDb;
use crate::server::app::create_app;
use crate::server::state::AppState;

/// Start the analytics collector server
pub async fn run(config_path: PathBuf) -> Result<()> {
    let config = load_collector_config(&config_path)?;

    // Ensure data directory exists
    std::fs::create_dir_all(&config.data.dir)?;

    let db_path = PathBuf::from(&config.data.dir).join("analytics.duckdb");
    let analytics_db = AnalyticsDb::open(&db_path)?;

    let addr = format!("{}:{}", config.server.host, config.server.port);
    tracing::info!("Starting zzz collector on {}", addr);

    let state = AppState::new(analytics_db, config);
    let app = create_app(state);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("Collector listening on http://{}", addr);
    axum::serve(listener, app).await?;

    Ok(())
}
