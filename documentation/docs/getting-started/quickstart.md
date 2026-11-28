# Quick Start

Get from zero to querying analytics in 5 minutes.

## 1. Configure the Collector

Create `zzz.toml`. S3-compatible storage is required:

```toml
[server]
host = "127.0.0.1"
port = 3001

[data]
dir = "data"

[auth]
keys = ["my-secret-api-key"]
ingest_requires_auth = false

[cors]
allowed_origins = ["http://localhost:4321"]

[consent]
mode = "exempt"
daily_salt = true

[lifecycle]
flush_interval_secs = 300
flush_max_rows = 10000
compaction_threshold_files = 10
compact_interval_hours = 24

[lifecycle.s3]
bucket = "zzz-analytics"
region = "us-east-1"
# endpoint = "https://account.r2.cloudflarestorage.com"  # for R2/MinIO
```

Set S3 credentials:

```bash
export AWS_ACCESS_KEY_ID=your-key
export AWS_SECRET_ACCESS_KEY=your-secret
```

## 2. Start the Collector

```bash
zzz serve --config zzz.toml
```

You should see:

```
INFO S3 storage: s3://zzz-analytics/v1/
INFO Starting zzz collector on 127.0.0.1:3001
```

## 3. Add Tracking to Your Site

```html
<script src="http://localhost:3001/analytics.js"
        data-endpoint="http://localhost:3001/api/analytics"
        async defer></script>
```

## 4. Register the Site in CLI

```bash
zzz site add mysite \
  --name "My Site" \
  --domain localhost \
  --collector-url http://localhost:3001 \
  --api-key my-secret-api-key \
  --s3-bucket zzz-analytics
```

## 5. Generate Traffic & Sync

Visit your site, click around. Then sync the data locally:

```bash
zzz sync
```

Output:

```
Remote manifest: 3 partitions, updated 2026-04-06 10:20:00
3 new partition(s) to sync (after start).
  Downloading data/request_logs/2026-04-06T10-15-00.parquet...
  Downloading data/engagement_events/2026-04-06T10-15-00.parquet...
Sync complete. 1523 request_logs, 456 events. Synced through 2026-04-06.
```

## 6. Query Locally

```bash
# Overview
zzz analytics overview

# Top content with engagement scoring
zzz insights top-content --format json

# Discover available commands (for agents)
zzz schema commands --format json

# Raw SQL
zzz analytics sql "SELECT path, COUNT(*) as views FROM request_logs GROUP BY path ORDER BY views DESC LIMIT 10"
```

## What's Next

- [Configuration Reference](configuration.md)
- [Sync](../cli/sync.md) -- incremental sync details
- [Query Engine](../analytics/query-engine.md) -- GA4-style structured queries
- [Content Insights](../analytics/index.md) -- agent-friendly optimization commands
- [Privacy & Consent](../collector/privacy.md) -- GDPR modes
