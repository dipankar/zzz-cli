use std::sync::Arc;
use tokio::time::{interval, Duration};

use crate::lifecycle::buffer::BufferManager;
use crate::lifecycle::compactor::Compactor;

/// Background flush loop: flushes buffer to S3 at configured intervals
pub async fn run_flush_loop(
    buffer: Arc<BufferManager>,
    flush_interval_secs: u64,
    _flush_max_rows: u64,
) {
    let mut ticker = interval(Duration::from_secs(flush_interval_secs));

    loop {
        ticker.tick().await;

        let row_count = buffer.row_count().unwrap_or(0);
        if row_count > 0 {
            tracing::info!("Flush triggered: {} rows in buffer", row_count);
            match buffer.flush_all().await {
                Ok(results) => {
                    for r in &results {
                        tracing::info!(
                            "Flushed {} rows: site={} table={} -> {}",
                            r.rows_flushed, r.site_id, r.table, r.parquet_key
                        );
                    }
                }
                Err(e) => tracing::error!("Flush error: {}", e),
            }
        }
    }
}

/// Background compaction loop: merges small Parquet files on S3
pub async fn run_compaction_loop(
    compactor: Arc<Compactor>,
    compact_interval_hours: u32,
) {
    // Delay the first compaction to let some data accumulate
    tokio::time::sleep(Duration::from_secs(60)).await;

    let mut ticker = interval(Duration::from_secs(compact_interval_hours as u64 * 3600));

    loop {
        ticker.tick().await;
        tracing::info!("Compaction check starting...");

        match compactor.discover_sites().await {
            Ok(sites) => {
                for site_id in &sites {
                    match compactor.compact_site(site_id).await {
                        Ok(report) => {
                            if report.daily_compactions > 0 || report.monthly_compactions > 0 {
                                tracing::info!(
                                    "Compacted site={}: {} daily, {} monthly, files {} → {}",
                                    site_id,
                                    report.daily_compactions,
                                    report.monthly_compactions,
                                    report.files_before,
                                    report.files_after,
                                );
                            }
                        }
                        Err(e) => tracing::error!("Compaction error for {}: {}", site_id, e),
                    }
                }
            }
            Err(e) => tracing::error!("Failed to discover sites for compaction: {}", e),
        }
    }
}
