# zzz

**Headless multi-site analytics CLI -- GA4 for agents**

zzz is a self-hosted analytics system built in Rust. It runs as a lightweight collector sidecar alongside your site (e.g. Astro in hybrid mode) and provides a powerful CLI for querying analytics, integrating webmaster data from Google Search Console and Bing, and managing data lifecycle with S3-compatible archival.

## Key Features

- **Single binary** -- `zzz serve` runs the collector, `zzz analytics` queries data
- **GA4-level querying** -- dimensions, metrics, filters, funnels, real-time, raw SQL
- **Multi-site** -- manage analytics for multiple sites from one CLI
- **Webmaster integration** -- Google Search Console + Bing Webmaster Tools
- **Data lifecycle** -- compact, split by time, archive to S3/R2/MinIO
- **Agent-first** -- JSON output, composable commands, pipe-friendly
- **Privacy-first** -- IP hashing, no cookies, self-hosted

## Quick Start

```bash
# Build
cargo build --release

# Start the collector (sidecar alongside your site)
./target/release/zzz serve --config zzz.toml

# Register a site in the CLI
zzz site add mysite \
  --name "My Site" \
  --domain example.com \
  --collector-url http://localhost:3001 \
  --api-key your-secret-key

# Query analytics
zzz analytics overview
zzz analytics pages --range 30d --format json
zzz analytics sql "SELECT path, COUNT(*) as views FROM request_logs GROUP BY path ORDER BY views DESC LIMIT 10"
```

Add the tracking snippet to your site:

```html
<script src="https://your-collector.com/analytics.js"
        data-endpoint="https://your-collector.com/api/analytics"
        async defer></script>
```

## Documentation

Full documentation is available in the `documentation/` directory:

```bash
cd documentation
pip install mkdocs-material
mkdocs serve
```

Visit [http://localhost:8000](http://localhost:8000) to browse the docs.

## Tech Stack

| Component | Technology |
|-----------|-----------|
| Language | Rust |
| Collector | Axum |
| Analytics DB | DuckDB |
| CLI | Clap |
| Tracking | analytics.js (vanilla JS, no dependencies) |

## Project Structure

```
zzz-cli/
  src/
    main.rs              # Entry point
    app.rs               # CLI definition (Clap)
    config.rs            # Configuration loading
    server/              # Collector server (Axum)
    db/                  # DuckDB connection, schema, query engine
    query/               # GA4-style query builder
    lifecycle/           # Data compaction, splitting, archival
    storage/             # S3-compatible object store
    client/              # HTTP clients (collector, GSC, Bing)
    auth/                # OAuth2 for GSC
    commands/            # CLI command implementations
    models/              # Data models
  analytics.js           # Tracking snippet
  zzz.toml               # Collector configuration
```

## License

MIT
