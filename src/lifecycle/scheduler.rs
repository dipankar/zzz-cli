use std::sync::Arc;
use tokio::time::{Duration, Instant, interval};

use crate::lifecycle::buffer::{BufferManager, FlushReport};
use crate::lifecycle::compactor::Compactor;

/// How often the flush loop checks the buffer size.
const FLUSH_CHECK_SECS: u64 = 5;

fn log_report(report: &FlushReport) {
    for r in &report.uploaded {
        tracing::info!(
            "Flushed {} rows: site={} table={} -> {}",
            r.rows_flushed,
            r.site_id,
            r.table,
            r.parquet_key
        );
    }
    if let Some(e) = &report.last_error {
        tracing::warn!(
            "{} spooled file(s) still waiting for S3 (will retry): {}",
            report.pending_files,
            e
        );
    }
}

/// Background flush loop: flushes the buffer to S3 every
/// `flush_interval_secs`, or sooner once it holds `flush_max_rows` rows.
/// Spooled files left by an earlier failure or restart are retried on every
/// interval.
pub async fn run_flush_loop(
    buffer: Arc<BufferManager>,
    flush_interval_secs: u64,
    flush_max_rows: u64,
) {
    let interval_secs = flush_interval_secs.max(1);
    let mut ticker = interval(Duration::from_secs(FLUSH_CHECK_SECS.min(interval_secs)));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut last_flush = Instant::now();

    // Upload anything left in the spool from a previous run.
    if buffer.pending_count() > 0 {
        log_report(&buffer.upload_pending().await);
    }

    loop {
        ticker.tick().await;

        let row_count = buffer.row_count().unwrap_or(0);
        let due = last_flush.elapsed() >= Duration::from_secs(interval_secs);
        let full = flush_max_rows > 0 && row_count >= flush_max_rows;
        if !(due || full) {
            continue;
        }
        last_flush = Instant::now();

        if row_count > 0 {
            tracing::info!(
                "Flush triggered ({}): {} rows in buffer",
                if full { "max rows" } else { "interval" },
                row_count
            );
            match buffer.flush_all().await {
                Ok(report) => log_report(&report),
                Err(e) => tracing::error!("Flush error: {}", e),
            }
        } else if buffer.pending_count() > 0 {
            log_report(&buffer.upload_pending().await);
        }
    }
}

/// Final flush on shutdown, bounded by `timeout`. Rows always reach the
/// local spool first, so a slow or unreachable S3 does not lose data: the
/// spool is uploaded on the next start.
pub async fn final_flush(buffer: &BufferManager, timeout: Duration) {
    let rows = buffer.row_count().unwrap_or(0);
    tracing::info!("Shutdown: flushing {} buffered rows", rows);
    match tokio::time::timeout(timeout, buffer.flush_all()).await {
        Ok(Ok(report)) => log_report(&report),
        Ok(Err(e)) => tracing::error!("Shutdown flush error: {}", e),
        Err(_) => tracing::warn!("Shutdown flush timed out after {:?}", timeout),
    }
    let pending = buffer.pending_count();
    if pending > 0 {
        tracing::warn!(
            "{} file(s) remain in the local spool and will be uploaded on next start",
            pending
        );
    }
}

/// Background compaction loop: merges small Parquet files on S3
pub async fn run_compaction_loop(compactor: Arc<Compactor>, compact_interval_hours: u32) {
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
