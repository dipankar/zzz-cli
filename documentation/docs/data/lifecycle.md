# Data Lifecycle

zzz manages analytics data through a buffer → flush → compact pipeline, all backed by S3.

## Pipeline

```
Events → In-Memory Buffer → Parquet Files on S3 → Compaction → Fewer Files
                                                          ↓
                                              CLI Sync → Local DuckDB
```

## Buffer & Flush

The collector maintains an in-memory DuckDB buffer. Events are written to the buffer on every request. Periodically, the buffer is flushed to S3 as Parquet files.

**Flush triggers:**

- Every `flush_interval_secs` (default: 300 = 5 minutes)
- When buffer exceeds `flush_max_rows` (default: 10,000)

Each flush creates one Parquet file per table per site:

```
s3://bucket/v1/example.com/data/request_logs/2026-04-06T10-15-00.parquet
s3://bucket/v1/example.com/data/engagement_events/2026-04-06T10-15-00.parquet
```

After flushing, the buffer is cleared and `manifest.json` is updated.

## Compaction

Over time, many small flush files accumulate. Compaction merges them into larger files to reduce S3 file count and improve query performance.

### Daily Compaction

When more than `compaction_threshold_files` (default: 10) exist for a single day, they're merged into one:

```
Before: 2026-04-06T10-15.parquet, ... (12 files)
After:  2026-04-06_compacted.parquet (1 file)
```

### Monthly Compaction

Daily files older than 30 days are merged into monthly files:

```
Before: 2026-03-01_compacted.parquet, ... (31 files)
After:  2026-03-01_2026-03-31_compacted.parquet (1 file)
```

### Triggering Compaction

- **Automatic**: collector runs compaction every `compact_interval_hours` (default: 24)
- **Manual**: `zzz data compact` runs compaction from CLI

## Data Erasure

For GDPR right to erasure:

```bash
zzz data erase --ip-hash <hash> --confirm
zzz data erase --session-id <id> --confirm
```

## Configuration

```toml
[lifecycle]
flush_interval_secs = 300
flush_max_rows = 10000
compaction_threshold_files = 10
compact_interval_hours = 24

[lifecycle.s3]
bucket = "zzz-analytics"
region = "us-east-1"
```
