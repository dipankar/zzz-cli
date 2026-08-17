# Schema Reference

All analytics data is stored in DuckDB. Tables are created automatically when the collector starts.

## request_logs

Server-side request data. One row per HTTP request to the collector.

| Column | Type | Description |
|--------|------|-------------|
| `id` | UUID | Primary key |
| `site_id` | VARCHAR | Domain being tracked |
| `timestamp` | TIMESTAMPTZ | Request timestamp |
| `method` | VARCHAR | HTTP method (GET, POST, etc.) |
| `path` | VARCHAR | URL path |
| `query_string` | VARCHAR | URL query parameters |
| `ip_hash` | VARCHAR | SHA-256 hash of client IP |
| `user_agent` | VARCHAR | Raw user agent string |
| `browser` | VARCHAR | Parsed browser name |
| `browser_version` | VARCHAR | Parsed browser version |
| `os` | VARCHAR | Parsed operating system |
| `os_version` | VARCHAR | Parsed OS version |
| `device_type` | VARCHAR | desktop, mobile, tablet, bot, unknown |
| `is_bot` | BOOLEAN | Whether the request is from a bot |
| `referrer` | VARCHAR | Full referrer URL |
| `referrer_domain` | VARCHAR | Referrer domain only |
| `utm_source` | VARCHAR | UTM source parameter |
| `utm_medium` | VARCHAR | UTM medium parameter |
| `utm_campaign` | VARCHAR | UTM campaign parameter |
| `utm_term` | VARCHAR | UTM term parameter |
| `utm_content` | VARCHAR | UTM content parameter |
| `country_code` | VARCHAR | ISO country code (from CDN headers) |
| `status_code` | SMALLINT | HTTP response status |
| `response_time_ms` | INTEGER | Server response time in ms |
| `response_size_bytes` | BIGINT | Response body size |

**Indexes:** `(site_id, timestamp)`, `(site_id, path)`, `(status_code)`

## sessions

Materialized session data derived from request_logs.

| Column | Type | Description |
|--------|------|-------------|
| `session_id` | VARCHAR | Session identifier |
| `site_id` | VARCHAR | Domain |
| `first_seen` | TIMESTAMPTZ | Session start time |
| `last_seen` | TIMESTAMPTZ | Last activity |
| `page_count` | INTEGER | Pages viewed in session |
| `entry_page` | VARCHAR | First page visited |
| `exit_page` | VARCHAR | Last page visited |
| `device_type` | VARCHAR | Device type |
| `browser` | VARCHAR | Browser |
| `os` | VARCHAR | Operating system |
| `country_code` | VARCHAR | Country |
| `referrer_domain` | VARCHAR | Traffic source |
| `utm_source` | VARCHAR | Campaign source |
| `utm_medium` | VARCHAR | Campaign medium |
| `utm_campaign` | VARCHAR | Campaign name |
| `duration_seconds` | INTEGER | Session duration |
| `is_bounce` | BOOLEAN | Single-page session |

**Indexes:** `(site_id, first_seen)`

## engagement_events

Client-side events from the analytics.js tracking script.

| Column | Type | Description |
|--------|------|-------------|
| `id` | UUID | Primary key |
| `site_id` | VARCHAR | Domain |
| `session_id` | VARCHAR | Client session ID |
| `page_path` | VARCHAR | Page where event occurred |
| `event_type` | VARCHAR | Event type (see below) |
| `event_data` | JSON | Event-specific payload |
| `timestamp` | TIMESTAMPTZ | Event timestamp |

**Event types:**

| Type | event_data | Description |
|------|-----------|-------------|
| `pageview` | `{ "referrer": "...", "user_agent": "..." }` | Page load |
| `scroll_depth` | `{ "depth": 75 }` | Scroll milestone (25/50/75/100) |
| `time_on_page` | `{ "seconds": 60 }` | Time milestone |
| `link_click` | `{ "href": "/about", "text": "About" }` | Internal link click |
| `external_click` | `{ "href": "https://...", "text": "..." }` | External link click |

**Indexes:** `(site_id, timestamp)`, `(session_id)`, `(page_path)`

## form_submissions

Form submission data.

| Column | Type | Description |
|--------|------|-------------|
| `id` | UUID | Primary key |
| `site_id` | VARCHAR | Domain |
| `form_id` | VARCHAR | Form identifier |
| `session_id` | VARCHAR | Client session ID |
| `page_path` | VARCHAR | Page with the form |
| `form_data` | JSON | Submitted form fields |
| `ip_hash` | VARCHAR | SHA-256 hash of submitter IP |
| `timestamp` | TIMESTAMPTZ | Submission time |

**Indexes:** `(site_id, timestamp)`, `(form_id)`

## data_partitions

Tracks data lifecycle partitions for splitting and archival.

| Column | Type | Description |
|--------|------|-------------|
| `partition_id` | VARCHAR | Primary key (e.g., "2025-Q4") |
| `site_id` | VARCHAR | Domain |
| `start_date` | DATE | Partition start date |
| `end_date` | DATE | Partition end date |
| `row_count` | BIGINT | Number of rows |
| `size_bytes` | BIGINT | Size on disk |
| `status` | VARCHAR | `active`, `archived`, `deleted` |
| `archived_at` | TIMESTAMPTZ | When archived to S3 |
| `archive_path` | VARCHAR | S3 path |
| `created_at` | TIMESTAMPTZ | When partition was created |

**Indexes:** `(site_id, status)`
