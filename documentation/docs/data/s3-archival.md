# S3 Storage

S3-compatible object storage is the primary storage backend for zzz. The collector buffers events in memory and flushes them as Parquet files to S3. The CLI syncs Parquet from S3 to a local DuckDB for querying.

## How It Works

```
Collector Buffer → Flush (Parquet) → S3 → Sync → Local DuckDB → Query
```

1. **Buffer**: Collector writes events to an in-memory DuckDB
2. **Flush**: Every 5 minutes (or 10K rows), exports buffer as Parquet files to S3
3. **Manifest**: `manifest.json` on S3 tracks all Parquet files with date ranges, sizes, checksums
4. **Compact**: Periodically merges small Parquet files into larger ones (fewer S3 files)
5. **Sync**: CLI reads manifest, downloads only new Parquet files, imports into local DuckDB
6. **Query**: All analytics queries run on local DuckDB (zero S3 API calls)

## S3 Layout

```
s3://bucket/{prefix}{site_id}/
  manifest.json                               # partition index
  data/
    request_logs/
      request_logs_2026-04-06T10-15-00_1a2b3c4d.parquet   # 5-min flush
      request_logs_2026-04-06T10-20-00_9f8e7d6c.parquet
      2026-04-06_compacted_0a1b2c3d.parquet               # daily compaction
      2026-04-01_2026-04-30_compacted_4e5f6a7b.parquet    # monthly compaction
    engagement_events/
      ...
    form_submissions/
      ...
```

## Configuration

### Collector (zzz.toml)

```toml
[lifecycle.s3]
endpoint = ""                  # empty for AWS S3
bucket = "your-bucket"       # bucket name (required)
prefix = "v1/"                 # key prefix
region = "us-east-1"
```

### CLI (~/.zzz/config.toml)

```toml
[sites.mysite.s3]
bucket = "your-bucket"
prefix = "v1/"
region = "us-east-1"
```

### Credentials

```bash
export AWS_ACCESS_KEY_ID=your-key
export AWS_SECRET_ACCESS_KEY=your-secret
```

## Supported Providers

| Provider | endpoint |
|----------|----------|
| AWS S3 | `""` (empty) |
| Cloudflare R2 | `https://ACCOUNT_ID.r2.cloudflarestorage.com` |
| MinIO | `http://minio.internal:9000` |
| DigitalOcean Spaces | `https://REGION.digitaloceanspaces.com` |

## Compaction

The collector runs compaction automatically (configurable interval). You can also trigger it manually:

```bash
zzz data compact
```

Two phases:

1. **Daily compaction**: merges many 5-minute flush files for a single day into one file
2. **Monthly compaction**: merges daily files older than 30 days into monthly files

## Manifest

`manifest.json` is the single source of truth. It lists every Parquet file with:

- S3 key, table name, date range (start, end)
- Row count, file size, SHA-256 checksum

The CLI reads the manifest to determine what to sync. Compaction atomically updates the manifest when files are merged.

## Sync Safety

Incremental sync is date-based. Already-synced data is never affected by S3 changes:

- Compaction of old files is invisible to sync (dates before `last_synced_date`)
- New data is downloaded as append-only (never truncates local DB)
- Use `zzz sync --force` for full re-download
