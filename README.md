# zzz

[![License](https://img.shields.io/github/license/dipankar/zzz-cli)](LICENSE)

**Headless multi-site analytics CLI -- "GA4 for agents"**

zzz is a self-hosted web analytics system in a single Rust binary. A small collector sidecar buffers events and flushes Parquet files to S3-compatible storage; the CLI syncs that data into a local DuckDB file and answers queries with JSON output that AI agents and scripts can consume directly.

"GA4" is used only as a point of comparison: zzz is an independent project and is not affiliated with or endorsed by Google.

## Architecture

```
Collector (zzz serve)          S3 Storage              CLI (zzz sync + query)
┌─────────────────┐     ┌──────────────────┐     ┌──────────────────┐
│ In-memory buffer │────►│ Parquet files     │────►│ Local DuckDB     │
│ Flush every 5min │     │ manifest.json     │     │ (zzz analytics)  │
│ Compact daily    │     │ Per-site prefixes │     │ No S3 at query   │
└─────────────────┘     └──────────────────┘     └──────────────────┘
```

## Features

- **S3-native storage** -- data is stored as Parquet on S3, R2, MinIO or DO Spaces; the collector keeps no local database.
- **Incremental sync** -- `zzz sync` downloads only partitions it has not seen and verifies SHA-256 checksums.
- **Structured querying** -- dimensions, metrics, filters, funnels, real-time and raw SQL over the local DuckDB.
- **Content insights** -- `zzz insights top-content`, `underperforming`, `trending`, `crawl-health` and more.
- **Funnels** -- create, run and delete saved sequential conversion funnels.
- **Schema introspection** -- `zzz schema` lets agents discover dimensions, metrics, tables and commands.
- **Multi-site** -- per-site S3 prefixes and per-site local databases.
- **GeoIP** -- optional MaxMind GeoLite2 lookup with CDN header fallback.
- **Privacy-minded defaults** -- no cookies, sessionStorage only, IP addresses hashed with a daily-rotating salt and never stored raw. See [Privacy & Consent](documentation/docs/collector/privacy.md).
- **Log ingestion** -- optional nginx/Caddy/Apache log parsing.
- **Data erasure** -- `zzz data erase` deletes rows by IP hash or session ID.

Not yet implemented (commands exist as placeholders): Google Search Console (`zzz gsc`), Bing Webmaster Tools (`zzz bing`), `zzz combine`, `zzz export`, and `zzz data split/archive/restore/delete`. See the [roadmap](documentation/docs/reference/roadmap.md).

## Install

zzz is not published on crates.io. Build from source (Rust 1.91.1+ and a C compiler are required; the first build compiles DuckDB and takes several minutes):

```bash
cargo install --git https://github.com/dipankar/zzz-cli
# or
git clone https://github.com/dipankar/zzz-cli && cd zzz-cli && cargo build --release
```

## Quick start

```bash
# 1. Configure the collector (see zzz.toml; the [lifecycle.s3] section is required)
#    [lifecycle.s3]
#    bucket = "your-bucket"
#    region = "us-east-1"
export AWS_ACCESS_KEY_ID=... AWS_SECRET_ACCESS_KEY=...
zzz serve --config zzz.toml

# 2. Add the tracking snippet to your site
# <script src="http://localhost:3001/analytics.js" data-endpoint="http://localhost:3001/api/analytics" async defer></script>

# 3. Register the site with the CLI
zzz site add mysite \
  --name "My Site" --domain example.com \
  --collector-url http://localhost:3001 --api-key your-key \
  --s3-bucket your-bucket

# 4. Sync from S3 and query locally
zzz sync
zzz analytics overview
zzz insights top-content --format json
zzz funnel create checkout --steps /cart,/checkout,/thank-you
zzz funnel run checkout --format json
zzz schema commands --format json
```

## Commands

| Command | Description |
|---------|-------------|
| `zzz serve` | Start the collector (buffer → S3) |
| `zzz site` | Manage registered sites |
| `zzz sync` | Sync S3 data to local DuckDB |
| `zzz analytics` | Query analytics (overview, pages, referrers, devices, countries, funnel, query, sql) |
| `zzz realtime` | Real-time active users |
| `zzz insights` | Content insights (top-content, underperforming, trending, declining, engagement, sources, conversions, crawl-health, compare) |
| `zzz funnel` | Saved funnels (create, list, run, delete) |
| `zzz schema` | Discover dimensions, metrics, filters, tables, commands |
| `zzz ingest` | Ingest web server logs (optional) |
| `zzz data` | Data lifecycle (status, compact, erase) |
| `zzz db` | Local database statistics |

## Documentation

The full documentation lives in [`documentation/docs`](documentation/docs/index.md) and can be served locally with MkDocs:

```bash
cd documentation
pip install mkdocs-material
mkdocs serve
```

## Releasing

Move the `[Unreleased]` entries in `CHANGELOG.md` under a new `## [X.Y.Z] - YYYY-MM-DD` heading, bump the version in `Cargo.toml`, and merge that to `main`.
Then tag the merge commit and push the tag: `git tag vX.Y.Z && git push origin vX.Y.Z`.
The release workflow creates the GitHub Release with that `CHANGELOG.md` section as its notes, and fails if the section is missing.

## License

MIT -- see [LICENSE](LICENSE).
