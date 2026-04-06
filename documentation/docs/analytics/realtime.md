# Real-Time Analytics

Real-time analytics shows active users and pages from the last 5 minutes.

## Usage

```bash
zzz realtime [--site mysite] [--format json]
```

## Output

```json
{
  "active_users": 42,
  "active_pages": 15,
  "top_pages": [
    { "page": "/blog/rust-guide", "users": 12 },
    { "page": "/", "users": 8 },
    { "page": "/pricing", "users": 5 }
  ]
}
```

## How It Works

Real-time data is derived by querying recent engagement events:

```sql
SELECT COUNT(DISTINCT session_id) as active_users
FROM engagement_events
WHERE timestamp > NOW() - INTERVAL '5 minutes'
```

This relies on the tracking script sending events within the 5-minute window. Page views, scroll events, and time-on-page events all contribute to "active" status.

## API

```
GET /api/v1/analytics/realtime
Authorization: Bearer your-key
```

Returns the same JSON structure as the CLI output.
