# Log Ingestion

`zzz ingest` is an optional command for parsing web server access logs (nginx, Caddy, Apache) into the collector's DuckDB. This captures bot/crawler traffic, SSR requests, and anything analytics.js doesn't see.

## Usage

```bash
# One-shot: parse entire log file
zzz ingest /var/log/nginx/access.log --site-id example.com

# Watch mode: tail and ingest new lines
zzz ingest --watch /var/log/nginx/access.log --site-id example.com

# Specify format explicitly
zzz ingest /var/log/nginx/access.log --site-id example.com --log-format combined
```

## Supported Formats

| Format | Description |
|--------|-------------|
| `auto` (default) | Auto-detect: tries JSON first, then Combined Log Format |
| `combined` | Apache/nginx Combined Log Format |
| `json` | JSON structured logs (Caddy, structured nginx) |

### Combined Log Format

```
203.0.113.42 - - [05/Apr/2026:10:15:30 +0000] "GET /blog/post HTTP/1.1" 200 4523 "https://google.com/" "Googlebot/2.1"
```

### JSON Format

Supply one JSON object per line. For Caddy, the request fields are nested.

```json
{"ts":1700000000.125,"request":{"remote_ip":"192.0.2.10","method":"POST","uri":"/submit?q=1","headers":{"User-Agent":["Example/1"],"Referer":["https://example.org/"]}},"status":201,"size":42}
```

The parser uses `request.remote_ip` (falling back to `request.client_ip`),
`request.method`, `request.uri`, and the first value of each `User-Agent`
and `Referer` header array. It also accepts flat nginx-style fields.

```json
{"remote_ip":"203.0.113.42","time":"2026-04-05T10:15:30Z","method":"GET","uri":"/blog/post","status":200,"size":4523,"user_agent":"Googlebot/2.1","duration":0.043}
```

Flat logs can also use `remote_addr`, `path` or `request_uri`,
`http_user_agent`, `http_referer` (or `referer`), and `body_bytes_sent`.
Both layouts store the query string separately from the path. The parser
looks for a top-level `time`, `ts` or `timestamp` in that order, as an
RFC 3339 string or a number of Unix seconds. It skips lines without a
recognisable timestamp.

## GeoIP

If a MaxMind .mmdb file is configured in `zzz.toml`, ingested logs get GeoIP lookup (country + city) from raw IPs before the IP is hashed.

## Privacy

IPs are hashed with the same daily-rotating salt as the collector (if `daily_salt = true`), ensuring consistent privacy treatment.
