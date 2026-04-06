# Collector Setup

## Starting the Collector

```bash
zzz serve --config zzz.toml
```

The collector creates the `data/` directory and `analytics.duckdb` file automatically on first run.

## Production Deployment

### Systemd Service

Create `/etc/systemd/system/zzz-collector.service`:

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
RestartSec=5
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl enable zzz-collector
sudo systemctl start zzz-collector
```

### Docker

```dockerfile
FROM rust:1.75-slim as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/zzz /usr/local/bin/zzz
COPY zzz.toml /etc/zzz/zzz.toml
VOLUME /data
EXPOSE 3001
CMD ["zzz", "serve", "--config", "/etc/zzz/zzz.toml"]
```

### Running Alongside Astro

In hybrid mode, Astro handles content rendering and zzz handles analytics. Both run on the same server:

```
                 ┌─── port 4321 ─── Astro (SSR + static)
Internet ───► nginx/caddy
                 └─── port 3001 ─── zzz collector
```

Your reverse proxy routes `/api/analytics/*` and `/analytics.js` to the zzz collector, and everything else to Astro.

Example Caddy configuration:

```
example.com {
    handle /api/analytics/* {
        reverse_proxy localhost:3001
    }
    handle /analytics.js {
        reverse_proxy localhost:3001
    }
    handle {
        reverse_proxy localhost:4321
    }
}
```

## Configuration

See the full [Configuration Reference](../getting-started/configuration.md) for all zzz.toml options.

## Data Directory

The collector stores its DuckDB database in the configured data directory:

```
data/
  analytics.duckdb          # active analytics database
  analytics.duckdb.wal      # write-ahead log
  archive/                  # split partitions (created by zzz data split)
    2025-Q4.duckdb
    2026-Q1.duckdb
```
