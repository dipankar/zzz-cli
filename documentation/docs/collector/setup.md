# Collector Setup

The collector runs as a sidecar alongside your site. It buffers analytics events in memory and flushes them as Parquet files to S3.

## Requirements

- S3-compatible storage (AWS S3, Cloudflare R2, MinIO, DO Spaces)
- S3 credentials (env vars or inline in config)

## Starting the Collector

```bash
zzz serve --config zzz.toml
```

The collector creates the temp `data/` directory automatically. All persistent data goes to S3.

## Minimal Configuration

```toml
[server]
host = "127.0.0.1"
port = 3001

[data]
dir = "data"

[auth]
keys = ["your-secret-key"]

[lifecycle.s3]
bucket = "zzz-analytics"
region = "us-east-1"
```

## What Happens on Startup

1. Initializes in-memory DuckDB buffer
2. Connects to S3
3. Starts background flush loop (every 5 min)
4. Starts background compaction loop (every 24h)
5. Loads GeoIP database if configured
6. Begins accepting HTTP requests

## Production Deployment

### Systemd Service

```ini
[Unit]
Description=zzz Analytics Collector
After=network.target

[Service]
Type=simple
User=zzz
WorkingDirectory=/opt/zzz
ExecStart=/opt/zzz/zzz serve --config /opt/zzz/zzz.toml
Restart=always
Environment=RUST_LOG=info
Environment=AWS_ACCESS_KEY_ID=your-key
Environment=AWS_SECRET_ACCESS_KEY=your-secret

[Install]
WantedBy=multi-user.target
```

### Running Alongside Astro

```
Internet → Reverse Proxy
             ├── /api/analytics/*  → zzz collector (port 3001)
             ├── /analytics.js     → zzz collector (port 3001)
             └── /*                → Astro (port 4321)
```

See [Astro Integration](../integrations/astro.md) for reverse proxy examples.

## Data Flow

```
Browser (analytics.js) → Collector (in-memory buffer) → S3 (Parquet files)
                                                              ↓
                                              zzz sync → Local DuckDB → zzz analytics
```

The collector itself has no persistent local state. If it crashes, only the unflushed buffer (at most 5 minutes of data) is lost. All flushed data is safely on S3.
