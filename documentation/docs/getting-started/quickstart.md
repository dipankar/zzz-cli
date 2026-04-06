# Quick Start

This guide gets you from zero to querying analytics in 5 minutes.

## 1. Configure the Collector

Create or edit `zzz.toml` in your project directory:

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
allowed_origins = ["http://localhost:4321"]  # your Astro dev server
```

## 2. Start the Collector

```bash
zzz serve --config zzz.toml
```

You should see:

```
INFO Starting zzz collector on 127.0.0.1:3001
INFO Collector listening on http://127.0.0.1:3001
```

## 3. Add Tracking to Your Site

Add the analytics.js snippet to your site's HTML. For Astro, add to your base layout:

```html
<script
  src="http://localhost:3001/analytics.js"
  data-endpoint="http://localhost:3001/api/analytics"
  async defer></script>
```

The collector serves the tracking script automatically at `/analytics.js`.

## 4. Register the Site in CLI

```bash
zzz site add mysite \
  --name "My Site" \
  --domain localhost \
  --collector-url http://localhost:3001 \
  --api-key my-secret-api-key
```

Verify connectivity:

```bash
zzz site status
```

## 5. Generate Some Traffic

Visit your site in a browser. Click around, scroll pages. The collector is now recording:

- Every HTTP request (server-side)
- Page views, scroll depth, time on page, link clicks (client-side)

## 6. Query Your Analytics

```bash
# Overview dashboard
zzz analytics overview

# Top pages
zzz analytics pages --range 7d

# JSON output (for piping to jq or agent consumption)
zzz analytics overview --format json

# Raw SQL against DuckDB
zzz analytics sql "SELECT path, COUNT(*) as views FROM request_logs GROUP BY path ORDER BY views DESC LIMIT 10"
```

## What's Next

- [Configuration Reference](configuration.md) -- full zzz.toml documentation
- [Collector API](../collector/api.md) -- all API endpoints
- [Query Engine](../analytics/query-engine.md) -- GA4-style structured queries
- [Multi-Site Setup](../integrations/multi-site.md) -- manage multiple domains
- [Astro Integration](../integrations/astro.md) -- detailed Astro hybrid mode guide
