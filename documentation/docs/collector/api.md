# API Reference

All endpoints are served by the zzz collector (`zzz serve`).

## Public Endpoints (Ingestion)

These endpoints receive tracking data. They do not require authentication by default; set `[auth].ingest_requires_auth = true` to require a `Bearer` key (for server-to-server senders; analytics.js cannot send one).

The body is parsed as JSON whatever the `Content-Type` (so `navigator.sendBeacon`, which sends `text/plain`, works). Input is validated:

| Field | Rule |
|-------|------|
| body | at most 64 KiB |
| `site_id` | optional; letters, digits and `. - _ : [ ]`, at most 253 chars (lower-cased) |
| `session_id` | 1-128 visible ASCII characters |
| `page_path` | 1-2048 characters, no control characters |
| `event_type` | one of `pageview`, `scroll_depth`, `time_on_page`, `link_click`, `external_click`, `element_visible` |
| `event_data` | at most 8 KiB of JSON |
| `form_id` (path) | letters, digits and `. - _`, at most 128 chars |
| `form_data` | a JSON object, at most 32 KiB |

Invalid requests get `400 Bad Request` with `{"error": {"code": "invalid_request", "message": "..."}}`.

### POST /api/analytics/pageview

Record a page view from the client.

**Request body:**

```json
{
  "session_id": "abc123",
  "page_path": "/blog/my-post",
  "site_id": "example.com",
  "referrer": "https://google.com",
  "user_agent": "Mozilla/5.0 ..."
}
```

**Response:** `200 OK` on success.

### POST /api/analytics/event

Record an engagement event (scroll, time on page, click).

**Request body:**

```json
{
  "session_id": "abc123",
  "page_path": "/blog/my-post",
  "site_id": "example.com",
  "event_type": "scroll_depth",
  "event_data": { "depth": 75 }
}
```

**Event types:** `scroll_depth`, `time_on_page`, `link_click`, `external_click`, `pageview`, `element_visible`

**Response:** `200 OK` on success.

### POST /api/forms/{form_id}

Record a form submission.

**Request body:**

```json
{
  "site_id": "example.com",
  "session_id": "abc123",
  "page_path": "/contact",
  "form_data": { "name": "Jane", "email": "jane@example.com" }
}
```

**Response:** `200 OK` on success.

### GET /analytics.js

Serves the tracking JavaScript snippet. Add this to your site:

```html
<script src="https://collector.example.com/analytics.js"
        data-endpoint="https://collector.example.com/api/analytics"
        async defer></script>
```

---

## Authenticated Endpoints

All endpoints under `/api/v1/` require a `Bearer` token:

```
Authorization: Bearer your-secret-key
```

The key must match one of the keys in the `[auth].keys` array in `zzz.toml`.

### GET /api/v1/analytics/overview

Get a traffic overview for a time period.

**Query parameters:**

| Parameter | Default | Description |
|-----------|---------|-------------|
| `range` | `30d` | Time range: `7d`, `30d`, `90d`, `1y`, or `{n}d` |
| `site_id` | all | Filter by site |

**Response:**

```json
{
  "period": "2026-03-06 to 2026-04-05",
  "total_pageviews": 45231,
  "unique_visitors": 12890,
  "avg_session_duration": 0.0,
  "bounce_rate": 0.0,
  "top_pages": [
    { "path": "/blog/rust-guide", "views": 3421, "unique": 2100 }
  ],
  "top_referrers": [
    { "domain": "google.com", "count": 8432 }
  ],
  "traffic_by_day": [
    { "date": "2026-04-01", "views": 1523, "unique": 890 }
  ],
  "device_breakdown": {
    "desktop": 25000,
    "mobile": 18000,
    "tablet": 2000,
    "bot": 231
  }
}
```

### POST /api/v1/analytics/query

Execute a GA4-style structured query.

**Request body:**

```json
{
  "site_id": "example.com",
  "date_range": { "start": "2026-03-01", "end": "2026-04-01" },
  "dimensions": ["page", "device_type"],
  "metrics": ["views", "unique_visitors"],
  "filters": [
    { "dimension": "device_type", "operator": "equals", "value": "desktop" }
  ],
  "order_by": [{ "field": "views", "direction": "desc" }],
  "limit": 100,
  "offset": 0
}
```

See [Query Engine](../analytics/query-engine.md) for full documentation on dimensions, metrics, and filters.

**Response:**

```json
{
  "rows": [ ... ],
  "total_rows": 42,
  "query_time_ms": 12
}
```

### POST /api/v1/analytics/sql

Execute a raw DuckDB SQL query (read-only).

**Request body:**

```json
{
  "sql": "SELECT path, COUNT(*) as views FROM request_logs GROUP BY path ORDER BY views DESC",
  "limit": 1000
}
```

Only `SELECT` queries are allowed. `INSERT`, `UPDATE`, `DELETE`, `DROP`, `CREATE`, and `ALTER` are rejected.

**Response:** Array of row objects.

### GET /api/v1/analytics/realtime

Get real-time analytics (active users in last 5 minutes).

**Response:**

```json
{
  "active_users": 42,
  "active_pages": 15,
  "top_pages": [
    { "page": "/blog/rust-guide", "users": 12 }
  ]
}
```

### GET /api/v1/forms

List all forms with submission counts.

**Query parameters:** `site_id` (optional)

**Response:**

```json
[
  { "form_id": "contact", "submission_count": 156 },
  { "form_id": "newsletter", "submission_count": 892 }
]
```

### GET /api/v1/forms/{form_id}

Get submissions for a specific form.

**Query parameters:** `site_id`, `limit` (default 50), `offset` (default 0)

### GET /api/v1/data/status

Get data lifecycle status (partitions, storage usage).

**Query parameters:** `site_id` (optional)

### POST /api/v1/data/compact

Trigger database compaction (CHECKPOINT + VACUUM).

### GET /api/v1/health

Health check. Returns server status and database stats.

**Response:**

```json
{
  "status": "ok",
  "timestamp": "2026-04-05T10:30:00Z",
  "stats": {
    "request_logs": 123456,
    "engagement_events": 45678,
    "form_submissions": 1234,
    "sessions": 0,
    "sites": 3
  }
}
```

### GET /api/v1/sites

List all distinct site IDs in the database.

**Response:**

```json
{
  "sites": ["example.com", "blog.example.com"]
}
```
