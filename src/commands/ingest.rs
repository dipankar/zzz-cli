use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::Path;

use anyhow::Result;

use crate::config::load_collector_config;
use crate::db::connection::AnalyticsDb;
use crate::geoip::GeoIpLookup;
use crate::ingest::parser::{self, LogFormat};
use crate::privacy::IpHasher;

/// Load GeoIP from config if configured
fn load_geoip(config: &crate::config::CollectorConfig) -> Option<GeoIpLookup> {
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
                tracing::warn!("Failed to load GeoIP database: {}", e);
                None
            }
        })
}

/// Ingest a log file (one-shot)
pub async fn run(
    logfile: &Path,
    format: LogFormat,
    site_id: &str,
    config_path: &Path,
) -> Result<()> {
    let config = load_collector_config(config_path)?;
    let db_path = std::path::PathBuf::from(&config.data.dir).join("analytics.duckdb");
    std::fs::create_dir_all(&config.data.dir)?;
    let db = AnalyticsDb::open(&db_path)?;
    let repo = db.repository();
    let geoip = load_geoip(&config);
    let (hasher, generated) = IpHasher::from_config(&config.consent);
    if generated {
        tracing::warn!(
            "[consent].ip_salt is not set: using a random per-run key, so ip_hash values will not match other runs or the collector"
        );
    }

    let file = std::fs::File::open(logfile)?;
    let reader = BufReader::new(file);

    let mut ingested = 0u64;
    let mut skipped = 0u64;

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };

        if line.trim().is_empty() {
            continue;
        }

        match parser::parse_line(&line, format, site_id, geoip.as_ref(), &hasher) {
            Some(log) => {
                if let Err(e) = repo.record_request(&log) {
                    tracing::warn!("Failed to ingest line: {}", e);
                    skipped += 1;
                } else {
                    ingested += 1;
                }
            }
            None => {
                skipped += 1;
            }
        }
    }

    eprintln!("Ingested {} lines, skipped {}", ingested, skipped);
    Ok(())
}

/// Watch a log file and ingest new lines as they appear
pub async fn watch(
    logfile: &Path,
    format: LogFormat,
    site_id: &str,
    config_path: &Path,
) -> Result<()> {
    let config = load_collector_config(config_path)?;
    let db_path = std::path::PathBuf::from(&config.data.dir).join("analytics.duckdb");
    std::fs::create_dir_all(&config.data.dir)?;
    let db = AnalyticsDb::open(&db_path)?;
    let repo = db.repository();
    let geoip = load_geoip(&config);
    let (hasher, generated) = IpHasher::from_config(&config.consent);
    if generated {
        tracing::warn!(
            "[consent].ip_salt is not set: using a random per-run key, so ip_hash values will not match other runs or the collector"
        );
    }

    let mut file = std::fs::File::open(logfile)?;
    file.seek(SeekFrom::End(0))?;

    tracing::info!("Watching {} for new log lines...", logfile.display());

    let mut reader = BufReader::new(file);
    let mut line = String::new();
    let mut ingested = 0u64;

    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => {
                tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            }
            Ok(_) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if let Some(log) =
                    parser::parse_line(trimmed, format, site_id, geoip.as_ref(), &hasher)
                {
                    if let Err(e) = repo.record_request(&log) {
                        tracing::warn!("Failed to ingest line: {}", e);
                    } else {
                        ingested += 1;
                        if ingested.is_multiple_of(1000) {
                            tracing::info!("Ingested {} lines", ingested);
                        }
                    }
                }
            }
            Err(e) => {
                tracing::error!("Error reading log file: {}", e);
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
            }
        }
    }
}
