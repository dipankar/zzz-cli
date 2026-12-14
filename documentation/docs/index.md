# zzz

**Headless multi-site analytics CLI -- "GA4 for agents"**

"GA4" is used only as a point of comparison: zzz is an independent project and is not affiliated with or endorsed by Google.

zzz is a self-hosted analytics system built in Rust. It provides two capabilities in a single binary:

1. **Collector** (`zzz serve`) -- a lightweight analytics server that runs as a sidecar alongside your site, collecting page views, engagement events, and form submissions via a JavaScript tracking snippet
2. **CLI** (`zzz analytics`, `zzz gsc`, etc.) -- a powerful command-line interface for querying analytics, pulling Google Search Console and Bing Webmaster data, and combining insights across sources

## Architecture

```
                                    ┌─────────────────┐
                                    │   Your Site      │
                                    │  (e.g. Astro)    │
                                    │                  │
                                    │  <script src=    │
                                    │   "/analytics.js"│
                                    │   ...>           │
                                    └────────┬─────────┘
                                             │ pageview, scroll,
                                             │ time, clicks
                                             ▼
┌──────────────┐  queries   ┌────────────────────────────┐
│              │◄──────────►│     zzz collector           │
│   zzz CLI    │            │     (zzz serve)             │
│              │            │                             │
│  analytics   │            │  POST /api/analytics/*      │
│  gsc         │            │  GET  /api/v1/analytics/*   │
│  bing        │            │  GET  /analytics.js         │
│  combine     │            │                             │
│  data        │            │  ┌─────────────────────┐   │
└──────┬───────┘            │  │    DuckDB            │   │
       │                    │  │  request_logs        │   │
       │ pull               │  │  sessions            │   │
       ▼                    │  │  engagement_events   │   │
┌──────────────┐            │  │  form_submissions    │   │
│ ~/.zzz/      │            │  └─────────────────────┘   │
│  config.toml │            └────────────────────────────┘
│  data/*.duckdb│
│  tokens/     │
└──────────────┘
```

## Key Features

- **Single binary** -- collector and CLI in one `zzz` executable
- **GA4-level querying** -- dimensions, metrics, filters, funnels, real-time, raw SQL
- **Multi-site** -- manage analytics for multiple domains from one CLI
- **Webmaster integration** (planned) -- Google Search Console + Bing Webmaster Tools
- **Data lifecycle** -- Parquet on S3-compatible stores with automatic compaction
- **Agent-first** -- JSON/CSV/table output, composable commands, pipe-friendly
- **Privacy-first** -- IP hashing (SHA-256), no cookies, session-only storage, self-hosted

## What zzz Tracks

The collector captures two types of data:

**Server-side (automatic for every request):**

- HTTP method, path, query string, status code, response time
- User agent parsing (browser, OS, device type, bot detection)
- Referrer and referrer domain
- UTM parameters (source, medium, campaign, term, content)
- Country code (from CDN headers: Cloudflare, Vercel, AWS)

**Client-side (via analytics.js):**

- Page views with session ID
- Scroll depth (25%, 50%, 75%, 100%)
- Time on page (10s, 30s, 60s, 120s, 300s intervals + final)
- Link clicks (internal and external)

## Next Steps

- [Installation](getting-started/installation.md) -- build from source
- [Quick Start](getting-started/quickstart.md) -- get running in 5 minutes
- [Configuration](getting-started/configuration.md) -- full config reference
