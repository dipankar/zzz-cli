# zzz

**Headless multi-site analytics CLI -- GA4 for agents**

zzz is a self-hosted analytics system built in Rust. A lightweight collector sidecar buffers events and flushes Parquet files to S3-compatible storage. The CLI syncs data locally and provides GA4-level querying, content optimization insights, funnel analysis, and webmaster data integration -- all designed for AI agents.

## Architecture

```
Collector (zzz serve)          S3 Storage              CLI (zzz sync + query)
┌─────────────────┐     ┌──────────────────┐     ┌──────────────────┐
│ In-memory buffer │────►│ Parquet files     │────►│ Local DuckDB     │
│ Flush every 5min │     │ manifest.json     │     │ (zzz analytics)  │
│ Compact daily    │     │ Per-site prefixes │     │ Zero S3 at query │
└─────────────────┘     └──────────────────┘     └──────────────────┘
```

## Key Features

- **S3-native storage** -- all data stored as Parquet on S3/R2/MinIO. No local DB on the collector.
- **Incremental sync** -- CLI downloads only new data. Already-synced data unaffected by S3 compaction.
- **GA4-level querying** -- dimensions, metrics, filters, funnels, real-time, raw SQL
- **Content insights** -- `zzz insights top-content`, `underperforming`, `trending`, `crawl-health`
- **Funnel management** -- agents create, run, and manage sequential conversion funnels
- **Schema introspection** -- `zzz schema` for agents to discover available dimensions/metrics/commands
- **Multi-site** -- per-site S3 prefixes, per-site local DuckDB
- **Webmaster integration** -- Google Search Console + Bing Webmaster Tools
- **GeoIP** -- MaxMind GeoLite2 with CDN header fallback
- **Privacy-first** -- GDPR-exempt by default (daily-rotating IP salt, no cookies, sessionStorage only)
- **Log ingestion** -- optional nginx/Caddy/Apache log parsing
- **Data erasure** -- `zzz data erase` for GDPR right to erasure
- **Agent-first** -- JSON output with self-describing ResponseEnvelope, composable commands

## Quick Start

```bash
# Build
cargo build --release

# Configure collector (zzz.toml must include S3 settings)
cat zzz.toml
# [lifecycle.s3]
# bucket = "zzz-analytics"
# region = "us-east-1"

# Start collector
zzz serve --config zzz.toml

# Register a site (S3 bucket required)
zzz site add mysite \
  --name "My Site" --domain example.com \
  --collector-url http://localhost:3001 --api-key your-key \
  --s3-bucket zzz-analytics

# Add tracking to your site
# <script src="http://localhost:3001/analytics.js" data-endpoint="http://localhost:3001/api/analytics" async defer></script>

# Sync data from S3 to local DuckDB
zzz sync

# Query locally (zero S3 calls)
zzz analytics overview
zzz insights top-content --format json
zzz insights crawl-health
zzz funnel create checkout --steps /cart,/checkout,/thank-you
zzz funnel run checkout --format json
zzz schema commands --format json
```

## Commands

| Command | Description |
|---------|-------------|
| `zzz serve` | Start collector (buffer → S3) |
| `zzz site` | Manage registered sites |
| `zzz sync` | Sync S3 data to local DuckDB |
| `zzz analytics` | Query analytics (overview, pages, referrers, devices, countries, funnel, query, sql) |
| `zzz realtime` | Real-time active users |
| `zzz insights` | Content optimization (top-content, underperforming, trending, declining, engagement, sources, conversions, crawl-health, compare) |
| `zzz funnel` | Saved funnel management (create, list, run, delete) |
| `zzz schema` | Discover dimensions, metrics, filters, tables, commands |
| `zzz gsc` | Google Search Console data |
| `zzz bing` | Bing Webmaster Tools data |
| `zzz combine` | Combine analytics + webmaster data |
| `zzz ingest` | Ingest web server logs (optional) |
| `zzz data` | Data lifecycle (status, compact, split, archive, erase) |
| `zzz db` | Local database operations |
| `zzz export` | Export data |

## Tech Stack

| Component | Technology |
|-----------|-----------|
| Language | Rust |
| Collector | Axum |
| Analytics DB | DuckDB (local query), Parquet (S3 storage) |
| Object Storage | AWS S3 / Cloudflare R2 / MinIO / DO Spaces |
| GeoIP | MaxMind GeoLite2 |
| CLI | Clap |
| Tracking | analytics.js (vanilla JS, no cookies) |

## Documentation

```bash
cd documentation
pip install mkdocs-material
mkdocs serve
```

## License

MIT
