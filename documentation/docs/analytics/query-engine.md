# Query Engine

The zzz query engine translates structured JSON queries into DuckDB SQL. This provides GA4-style analytics querying with full control over dimensions, metrics, filters, ordering, and pagination.

## Usage

### CLI

```bash
zzz analytics query '{
  "site_id": "example.com",
  "date_range": { "start": "2026-03-01", "end": "2026-04-01" },
  "dimensions": ["page", "device_type"],
  "metrics": ["views", "unique_visitors"],
  "filters": [
    { "dimension": "device_type", "operator": "equals", "value": "desktop" }
  ],
  "order_by": [{ "field": "views", "direction": "desc" }],
  "limit": 50
}'
```

### API

```
POST /api/v1/analytics/query
Content-Type: application/json
Authorization: Bearer your-key
```

Same JSON body as the CLI.

### Validation

- `date_range.start` and `date_range.end` must be `YYYY-MM-DD` or RFC 3339 timestamps (`2026-03-01T00:00:00Z`).
- Each `order_by.field` must be one of the request's dimensions or metrics (for example `views` or `page`).
- Dates, `site_id` and filter values are passed to DuckDB as bound parameters, never pasted into the SQL.

Requests that fail validation return `400 Bad Request`.

## Available Dimensions

Dimensions define how data is grouped.

| Dimension | Column | Description |
|-----------|--------|-------------|
| `page` | `path` | Page URL path |
| `device_type` | `device_type` | desktop, mobile, tablet |
| `browser` | `browser` | Chrome, Firefox, Safari, etc. |
| `os` | `os` | Windows, macOS, Linux, iOS, Android |
| `country` | `country_code` | ISO country code |
| `referrer` | `referrer_domain` | Referring domain |
| `utm_source` | `utm_source` | Campaign source |
| `utm_medium` | `utm_medium` | Campaign medium |
| `utm_campaign` | `utm_campaign` | Campaign name |
| `date` | `DATE_TRUNC('day', timestamp)` | Day-level granularity |
| `hour` | `EXTRACT(HOUR FROM timestamp)` | Hour of day (0-23) |
| `day_of_week` | `EXTRACT(DOW FROM timestamp)` | Day of week (0=Sun) |
| `is_bot` | `is_bot` | Bot vs human traffic |
| `entry_page` | `sessions.entry_page` | Landing page (requires sessions) |
| `exit_page` | `sessions.exit_page` | Exit page (requires sessions) |

## Available Metrics

Metrics define what is computed.

| Metric | SQL | Description |
|--------|-----|-------------|
| `views` | `COUNT(*)` | Total page views |
| `unique_visitors` | `COUNT(DISTINCT ip_hash)` | Unique visitors |
| `sessions` | `COUNT(DISTINCT session_id)` | Session count |
| `avg_session_duration` | `AVG(duration_seconds)` | Average session length |
| `bounce_rate` | `AVG(CASE WHEN is_bounce THEN 1.0 ELSE 0.0 END)` | Bounce rate |
| `pages_per_session` | `AVG(page_count)` | Pages per session |
| `avg_response_time` | `AVG(response_time_ms)` | Server response time |

!!! note
    `sessions`, `avg_session_duration`, `bounce_rate`, and `pages_per_session` query the `sessions` table. The other metrics query `request_logs`.

## Filter Operators

| Operator | Description | Example |
|----------|-------------|---------|
| `equals` | Exact match | `"value": "desktop"` |
| `not_equals` | Not equal | `"value": "bot"` |
| `contains` | Substring match | `"value": "/blog/"` |
| `not_contains` | Not substring | `"value": "/admin"` |
| `regex` | Regular expression | `"value": "^/blog/.*"` |
| `greater_than` | Greater than | `"value": "100"` |
| `less_than` | Less than | `"value": "500"` |

## Examples

### Top pages by device type

```json
{
  "date_range": { "start": "2026-03-01", "end": "2026-04-01" },
  "dimensions": ["page", "device_type"],
  "metrics": ["views", "unique_visitors"],
  "order_by": [{ "field": "views", "direction": "desc" }],
  "limit": 20
}
```

### Daily traffic trend

```json
{
  "site_id": "example.com",
  "date_range": { "start": "2026-03-01", "end": "2026-04-01" },
  "dimensions": ["date"],
  "metrics": ["views", "unique_visitors"],
  "order_by": [{ "field": "date", "direction": "asc" }]
}
```

### Mobile traffic from Google

```json
{
  "date_range": { "start": "2026-03-01", "end": "2026-04-01" },
  "dimensions": ["page"],
  "metrics": ["views"],
  "filters": [
    { "dimension": "device_type", "operator": "equals", "value": "mobile" },
    { "dimension": "referrer", "operator": "contains", "value": "google" }
  ],
  "order_by": [{ "field": "views", "direction": "desc" }],
  "limit": 10
}
```

### UTM campaign performance

```json
{
  "date_range": { "start": "2026-03-01", "end": "2026-04-01" },
  "dimensions": ["utm_source", "utm_medium", "utm_campaign"],
  "metrics": ["views", "unique_visitors"],
  "order_by": [{ "field": "unique_visitors", "direction": "desc" }]
}
```

## Response Format

```json
{
  "rows": [
    { "page": "/blog/rust-guide", "device_type": "desktop", "views": 3421, "unique_visitors": 2100 },
    { "page": "/blog/rust-guide", "device_type": "mobile", "views": 1205, "unique_visitors": 890 }
  ],
  "total_rows": 2,
  "query_time_ms": 12
}
```
