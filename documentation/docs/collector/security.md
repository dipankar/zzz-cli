# Security

## Authentication

The collector uses Bearer token authentication for query endpoints. Configure API keys in `zzz.toml`:

```toml
[auth]
keys = ["key-1", "key-2"]
ingest_requires_auth = false
```

Requests to `/api/v1/*` endpoints must include:

```
Authorization: Bearer key-1
```

### Ingestion Authentication

By default, the public ingestion endpoints (`/api/analytics/pageview`, `/api/analytics/event`, `/api/forms/*`) do not require authentication. This allows the tracking script to send events from any browser.

Set `ingest_requires_auth = true` to require auth on ingestion endpoints too. Note that this means your API key would be exposed in client-side JavaScript, so this is only useful for server-to-server ingestion.

## CORS

Configure allowed origins to restrict which sites can send analytics:

```toml
[cors]
allowed_origins = [
  "https://example.com",
  "https://blog.example.com"
]
```

An empty list allows all origins. In production, set this to your site's domains.

## IP Privacy

zzz never stores raw IP addresses. All IPs are hashed using SHA-256 before storage:

```
203.0.113.42 → sha256 → a3f2b8c9d1e4f5...
```

This allows counting unique visitors without storing personally identifiable information.

## No Cookies

The tracking script uses `sessionStorage` only. No cookies are set, no data persists across browser sessions.

## SQL Injection Protection

The `/api/v1/analytics/sql` endpoint runs each request as a single read-only query: the SQL is wrapped as a subquery, so statements such as `INSERT`, `DELETE`, `DROP`, `COPY`, `ATTACH`, `INSTALL`, `LOAD` and `SET` are rejected, as is more than one statement.

The database it queries is locked down: external access is disabled (no `read_text`, `read_csv` or other file reads, no file writes, no `ATTACH`), extensions cannot be installed or loaded, and the configuration is locked so a query cannot change these settings. The collector's own spool directory is the only path the buffer database can write to.

The structured query endpoint (`/api/v1/analytics/query`) builds SQL programmatically and does not accept raw SQL input. Dates must be `YYYY-MM-DD` or RFC 3339 timestamps, `order_by` fields must be one of the selected dimensions or metrics, and dates, site IDs and filter values are passed as bound parameters.

## Recommendations

1. Use strong, random API keys (at least 32 characters)
2. Set `allowed_origins` to your specific domains in production
3. Run the collector behind a reverse proxy with TLS (HTTPS)
4. Restrict network access to the collector's port
5. Regularly rotate API keys
