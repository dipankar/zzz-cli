# SQL Queries

For maximum flexibility, zzz supports direct DuckDB SQL queries against the analytics database.

## Usage

```bash
zzz analytics sql '<SQL>' [--format json]
```

## Examples

### Top pages by views

```bash
zzz analytics sql "
  SELECT path, COUNT(*) as views, COUNT(DISTINCT ip_hash) as unique
  FROM request_logs
  WHERE is_bot = false AND status_code = 200
  GROUP BY path
  ORDER BY views DESC
  LIMIT 20
"
```

### Hourly traffic pattern

```bash
zzz analytics sql "
  SELECT EXTRACT(HOUR FROM timestamp) as hour, COUNT(*) as requests
  FROM request_logs
  WHERE is_bot = false
  GROUP BY hour
  ORDER BY hour
"
```

### Browser market share

```bash
zzz analytics sql "
  SELECT browser, COUNT(*) as count,
         ROUND(COUNT(*) * 100.0 / SUM(COUNT(*)) OVER (), 1) as pct
  FROM request_logs
  WHERE is_bot = false AND browser IS NOT NULL
  GROUP BY browser
  ORDER BY count DESC
"
```

### Engagement metrics by page

```bash
zzz analytics sql "
  SELECT page_path,
         COUNT(CASE WHEN event_type = 'scroll_depth' THEN 1 END) as scroll_events,
         COUNT(CASE WHEN event_type = 'time_on_page' THEN 1 END) as time_events,
         COUNT(CASE WHEN event_type = 'link_click' THEN 1 END) as click_events
  FROM engagement_events
  GROUP BY page_path
  ORDER BY scroll_events DESC
  LIMIT 20
"
```

### UTM campaign attribution

```bash
zzz analytics sql "
  SELECT utm_source, utm_medium, utm_campaign,
         COUNT(*) as visits, COUNT(DISTINCT ip_hash) as unique_visitors
  FROM request_logs
  WHERE utm_source IS NOT NULL AND is_bot = false
  GROUP BY utm_source, utm_medium, utm_campaign
  ORDER BY unique_visitors DESC
"
```

### Form conversion rate

```bash
zzz analytics sql "
  SELECT
    (SELECT COUNT(DISTINCT ip_hash) FROM request_logs WHERE path = '/contact') as page_visitors,
    (SELECT COUNT(*) FROM form_submissions WHERE form_id = 'contact') as submissions
"
```

## Available Tables

| Table | Description |
|-------|-------------|
| `request_logs` | Server-side request data (every HTTP request) |
| `sessions` | Materialized session data |
| `engagement_events` | Client-side events (scroll, time, clicks) |
| `form_submissions` | Form submission data |
| `data_partitions` | Data lifecycle partition tracking |

See [Schema Reference](../data/schema.md) for full column documentation.

## Safety

Only a single read-only query is allowed (`SELECT`, `WITH ... SELECT`, `VALUES`). It runs as a subquery, so these are rejected:

- `INSERT`, `UPDATE`, `DELETE`, `DROP`, `CREATE`, `ALTER`
- `COPY`, `ATTACH`, `INSTALL`, `LOAD`, `SET`, `PRAGMA`
- more than one statement

Queries cannot read or write files (`read_text`, `read_csv`, `read_parquet` and similar fail) or load extensions.

Results are capped at the request's `limit` (10,000 rows by default), even if the query has a larger `LIMIT`.

## DuckDB Functions

zzz uses DuckDB, which supports a rich set of SQL functions:

- Date/time: `DATE_TRUNC()`, `EXTRACT()`, `DATEDIFF()`, `NOW()`
- String: `REGEXP_MATCHES()`, `CONCAT()`, `LOWER()`, `SPLIT_PART()`
- Aggregation: `COUNT()`, `SUM()`, `AVG()`, `MIN()`, `MAX()`, `APPROX_COUNT_DISTINCT()`
- Window: `ROW_NUMBER()`, `LAG()`, `LEAD()`, `SUM() OVER()`

See the [DuckDB documentation](https://duckdb.org/docs/sql/functions/overview) for the full function reference.
