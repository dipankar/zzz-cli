use std::path::{Path, PathBuf};
use std::sync::Arc;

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
    let geoip = config.geoip.mmdb_path.as_ref().and_then(|path| {
        match GeoIpLookup::open(Path::new(path)) {
            Ok(reader) => {
                tracing::info!("GeoIP database loaded from {}", path);
                Some(reader)
            }
            Err(e) => {
                tracing::warn!("Failed to load GeoIP database from {}: {}", path, e);
                None
            }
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
    tokio::spawn(async move {
        scheduler::run_flush_loop(buf_flush, flush_interval, flush_max).await;
    });

    // Spawn background compaction loop
    let compactor = Arc::new(Compactor::new(
        s3.clone(),
        config.data.dir.clone(),
        config.lifecycle.compaction_threshold_files,
    ));
    let compact_hours = config.lifecycle.compact_interval_hours;
    tokio::spawn(async move {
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
    axum::serve(listener, app).await?;

    Ok(())
}
