# Configuration

zzz uses two configuration files:

1. **`zzz.toml`** -- collector server configuration (lives alongside the collector)
2. **`~/.zzz/config.toml`** -- CLI configuration (lives on your local machine)

## Collector Configuration (zzz.toml)

```toml
[server]
host = "127.0.0.1"     # bind address
port = 3001             # listen port

[data]
dir = "data"            # directory for DuckDB analytics database

[auth]
keys = ["your-secret-key"]     # API keys for authenticated endpoints
ingest_requires_auth = false   # if true, pageview/event ingestion requires auth too

[cors]
allowed_origins = [            # origins allowed to send analytics
  "https://example.com",
  "https://blog.example.com"
]
# Leave empty to allow all origins

[lifecycle]
compact_interval_hours = 24    # how often to auto-compact (hours)
compact_scheduled_hour = 3     # hour of day to run compaction (0-23)
split_after_days = 90          # split data older than this into partitions
archive_after_days = 180       # archive partitions older than this to S3
max_local_storage_gb = 10      # archive oldest when local storage exceeds this

# S3-compatible object store for archival (optional)
[lifecycle.s3]
endpoint = ""                  # empty for AWS S3; set for MinIO/R2/DO Spaces
bucket = "zzz-analytics-archive"
prefix = "v1/"
region = "us-east-1"
# Credentials via AWS_ACCESS_KEY_ID / AWS_SECRET_ACCESS_KEY env vars
```

### Server Section

| Field | Default | Description |
|-------|---------|-------------|
| `host` | `127.0.0.1` | Address to bind the collector to |
| `port` | `3001` | Port to listen on |

### Data Section

| Field | Default | Description |
|-------|---------|-------------|
| `dir` | `data` | Directory for the DuckDB analytics database file |

### Auth Section

| Field | Default | Description |
|-------|---------|-------------|
| `keys` | `[]` | API keys for authenticated endpoints (query, lifecycle) |
| `ingest_requires_auth` | `false` | Whether pageview/event/form endpoints require auth |

### CORS Section

| Field | Default | Description |
|-------|---------|-------------|
| `allowed_origins` | `[]` | Allowed origins for CORS. Empty allows all. |

### Lifecycle Section

| Field | Default | Description |
|-------|---------|-------------|
| `compact_interval_hours` | `24` | Auto-compaction interval |
| `compact_scheduled_hour` | `3` | Hour of day for scheduled compaction |
| `split_after_days` | `90` | Data older than this is eligible for splitting |
| `archive_after_days` | `180` | Partitions older than this are eligible for archival |
| `max_local_storage_gb` | `10` | Maximum local storage before auto-archiving |

---

## CLI Configuration (~/.zzz/config.toml)

The CLI configuration manages your registered sites and preferences. It is automatically created when you run `zzz site add`.

```toml
[settings]
default_site = "mysite"    # site used when --site is not specified
output_format = "table"    # default output format: table, json, csv

[sites.mysite]
name = "My Production Site"
domain = "example.com"
collector_url = "https://collector.example.com:3001"
api_key = "your-secret-key"

[sites.mysite.gsc]
property_url = "sc-domain:example.com"

[sites.mysite.bing]
api_key = "bing-webmaster-api-key"
site_url = "https://example.com"

[sites.blog]
name = "Tech Blog"
domain = "blog.example.com"
collector_url = "https://collector.example.com:3001"
api_key = "another-secret-key"
```

### Settings

| Field | Default | Description |
|-------|---------|-------------|
| `default_site` | none | Site alias used when `--site` is not specified |
| `output_format` | `table` | Default output: `table`, `json`, or `csv` |

### Site Configuration

| Field | Required | Description |
|-------|----------|-------------|
| `name` | yes | Human-readable name |
| `domain` | yes | Domain being tracked |
| `collector_url` | yes | URL of the zzz collector for this site |
| `api_key` | yes | API key matching the collector's `[auth].keys` |
| `gsc.property_url` | no | Google Search Console property URL |
| `bing.api_key` | no | Bing Webmaster Tools API key |
| `bing.site_url` | no | Site URL registered in Bing Webmaster |

### ~/.zzz/ Directory Layout

```
~/.zzz/
  config.toml              # CLI configuration
  tokens/                  # OAuth2 tokens
    mysite_gsc.json        # GSC tokens for "mysite"
  data/                    # Local cached data
    mysite.duckdb          # Cached analytics + webmaster data
```
