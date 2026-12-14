use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;

use crate::config::load_collector_config;
use crate::db::connection::AnalyticsDb;
use crate::geoip::GeoIpLookup;
use crate::lifecycle::buffer::BufferManager;
use crate::lifecycle::compactor::Compactor;
use crate::lifecycle::scheduler;
use crate::server::app::create_app;
use crate::server::state::AppState;
use crate::storage::s3::S3Store;

/// Start the analytics collector server
pub async fn run(config_path: PathBuf) -> Result<()> {
    let config = load_collector_config(&config_path)?;

    // Ensure data directory exists (for temp files during flush)
    std::fs::create_dir_all(&config.data.dir)?;

    // Load GeoIP database if configured
    let geoip =
        config
            .geoip
            .mmdb_path
            .as_ref()
            .and_then(|path| match GeoIpLookup::open(Path::new(path)) {
                Ok(reader) => {
                    tracing::info!("GeoIP database loaded from {}", path);
                    Some(reader)
                }
                Err(e) => {
                    tracing::warn!("Failed to load GeoIP database from {}: {}", path, e);
                    None
                }
            });

    // S3 is always required — buffer writes in-memory, flush to S3
    let s3_config = &config.lifecycle.s3;
    tracing::info!("S3 storage: s3://{}/{}", s3_config.bucket, s3_config.prefix);
    let s3 = Arc::new(S3Store::new(s3_config).await?);
    let buffer = Arc::new(BufferManager::new(s3.clone(), config.data.dir.clone())?);

    // Spawn background flush loop
    let buf_flush = buffer.clone();
    let flush_interval = config.lifecycle.flush_interval_secs;
    let flush_max = config.lifecycle.flush_max_rows;
    let flush_task = tokio::spawn(async move {
        scheduler::run_flush_loop(buf_flush, flush_interval, flush_max).await;
    });

    // Spawn background compaction loop
    let compactor = Arc::new(Compactor::new(
        s3.clone(),
        config.data.dir.clone(),
        config.lifecycle.compaction_threshold_files,
    ));
    let compact_hours = config.lifecycle.compact_interval_hours;
    let compact_task = tokio::spawn(async move {
        scheduler::run_compaction_loop(compactor, compact_hours).await;
    });

    if config.consent.daily_salt {
        tracing::info!("Privacy: daily-rotating IP salt enabled");
    }

    let analytics_db = AnalyticsDb::from_connection(buffer.connection());

    let addr = format!("{}:{}", config.server.host, config.server.port);
    tracing::info!("Starting zzz collector on {}", addr);

    let state = AppState::new(analytics_db, config, geoip);
    let app = create_app(state);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("Collector listening on http://{}", addr);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    // Server has stopped accepting requests and drained in-flight ones.
    // Stop the background loops (safe: spooled files survive cancellation)
    // and flush whatever is still in memory.
    flush_task.abort();
    compact_task.abort();
    scheduler::final_flush(&buffer, SHUTDOWN_FLUSH_TIMEOUT).await;
    tracing::info!("Collector stopped");

    Ok(())
}

const SHUTDOWN_FLUSH_TIMEOUT: Duration = Duration::from_secs(60);

/// Resolves on Ctrl-C (SIGINT) or SIGTERM.
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::error!("Failed to listen for Ctrl-C: {}", e);
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(e) => {
                tracing::error!("Failed to listen for SIGTERM: {}", e);
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => tracing::info!("Received Ctrl-C, shutting down"),
        _ = terminate => tracing::info!("Received SIGTERM, shutting down"),
    }
}
