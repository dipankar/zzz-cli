# Data Lifecycle

zzz provides tools to manage analytics data as it grows: compaction, splitting into time-bounded partitions, and archival to object stores.

## Lifecycle Flow

```
Active Data ──► Split ──► Partition Files ──► Archive ──► S3
(analytics.duckdb)    (data/archive/*.duckdb)       (s3://bucket/...)
```

## Compaction

Compaction optimizes the active database by running DuckDB's CHECKPOINT and VACUUM operations.

```bash
zzz data compact
```

This:

- Flushes the write-ahead log (WAL)
- Reclaims space from deleted rows
- Optimizes storage layout

Compaction can also be triggered via the API:

```
POST /api/v1/data/compact
```

### Auto-Compaction

The collector can run compaction automatically. Configure in `zzz.toml`:

```toml
[lifecycle]
compact_interval_hours = 24    # every 24 hours
compact_scheduled_hour = 3     # at 3 AM
```

## Splitting

Splitting moves old data from the active database into separate, time-bounded DuckDB files.

```bash
zzz data split --before 90
```

This:

1. Identifies data older than 90 days
2. Exports it to `data/archive/{YYYY-QN}.duckdb`
3. Deletes the exported rows from the active database
4. Registers the partition in the `data_partitions` table

After splitting:

```
data/
  analytics.duckdb              # only recent 90 days
  archive/
    2025-Q4.duckdb              # Oct-Dec 2025
    2026-Q1.duckdb              # Jan-Mar 2026
```

## Status

View the current data lifecycle state:

```bash
zzz data status
```

Shows active data period, row counts, storage usage, and partition list.

## Archival

See [S3 Archival](s3-archival.md) for pushing partitions to object storage.

## Configuration

```toml
[lifecycle]
compact_interval_hours = 24    # auto-compaction interval
compact_scheduled_hour = 3     # hour to run compaction
split_after_days = 90          # data eligible for splitting
archive_after_days = 180       # partitions eligible for archival
max_local_storage_gb = 10      # auto-archive when exceeded
```
