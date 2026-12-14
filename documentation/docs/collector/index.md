# Collector

The zzz collector is a lightweight analytics server that runs as a sidecar alongside your site. It:

- Serves the `analytics.js` tracking snippet
- Receives page views, engagement events, and form submissions
- Logs every incoming request (server-side analytics)
- Buffers events in memory (DuckDB) and flushes them as Parquet files to S3-compatible storage
- Exposes authenticated API endpoints for querying

## How It Works

The collector is started with `zzz serve`:

```bash
zzz serve --config zzz.toml
```

It opens two classes of endpoints:

**Public (ingestion):**

- `POST /api/analytics/pageview` -- record a page view
- `POST /api/analytics/event` -- record an engagement event
- `POST /api/forms/{form_id}` -- record a form submission
- `GET /analytics.js` -- serve the tracking script

**Authenticated (querying):**

- `GET /api/v1/analytics/overview` -- traffic overview
- `POST /api/v1/analytics/query` -- GA4-style structured query
- `POST /api/v1/analytics/sql` -- raw DuckDB SQL
- `GET /api/v1/analytics/realtime` -- real-time active users
- `GET /api/v1/forms` -- list forms
- `GET /api/v1/data/status` -- data lifecycle status
- `POST /api/v1/data/compact` -- trigger compaction
- `GET /api/v1/health` -- health check
- `GET /api/v1/sites` -- list tracked site IDs

Authenticated endpoints require a `Bearer` token in the `Authorization` header matching one of the keys in `[auth].keys`.

## Multi-Site Support

The collector supports multiple sites from a single instance. Each tracked event includes a `site_id` (derived from the request's `Origin`/`Host` header or sent explicitly by analytics.js). All query endpoints accept a `?site_id=` filter.

## In This Section

- [Setup](setup.md) -- deployment and configuration
- [API Reference](api.md) -- complete endpoint documentation
- [Tracking Script](tracking.md) -- analytics.js integration
- [Security](security.md) -- authentication, CORS, privacy
