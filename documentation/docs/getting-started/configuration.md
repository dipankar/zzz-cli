# Configuration

zzz uses two configuration files:

1. **`zzz.toml`** -- collector server configuration (lives alongside the collector)
2. **`~/.zzz/config.toml`** -- CLI configuration (lives on your local machine)

## Collector Configuration (zzz.toml)

```toml
[server]
host = "127.0.0.1"
port = 3001

[data]
dir = "data"                       # temp dir for buffer flush files

[auth]
keys = ["your-secret-key"]
ingest_requires_auth = false

[cors]
allowed_origins = ["https://example.com"]

[geoip]
# mmdb_path = "/path/to/GeoLite2-City.mmdb"

[consent]
mode = "exempt"                    # exempt | strict | notice
daily_salt = true                  # mix the date into ip_hash so it rotates daily
# ip_salt = "long-random-secret"   # secret key for ip_hash; if unset, a random
#                                  # in-memory key is used (hashes change on restart)

[lifecycle]
flush_interval_secs = 300          # flush buffer to S3 every 5 min
flush_max_rows = 10000             # or when buffer hits 10K rows
compaction_threshold_files = 10    # compact when >10 files per day
compact_interval_hours = 24        # run compaction loop every 24h

[lifecycle.s3]
endpoint = ""                      # empty for AWS S3; set for R2/MinIO
bucket = "your-bucket"           # S3 bucket name (required)
prefix = "v1/"                     # key prefix
region = "us-east-1"
# access_key_id = "..."           # or use AWS_ACCESS_KEY_ID env var
# secret_access_key = "..."       # or use AWS_SECRET_ACCESS_KEY env var
```

### Section Reference

| Section | Field | Default | Description |
|---------|-------|---------|-------------|
| `server` | `host` | `127.0.0.1` | Bind address |
| `server` | `port` | `3001` | Listen port |
| `data` | `dir` | `data` | Temp directory for flush files |
| `auth` | `keys` | `[]` | API keys for `/api/v1/*` endpoints |
| `auth` | `ingest_requires_auth` | `false` | Require auth on ingestion endpoints |
| `cors` | `allowed_origins` | `[]` | CORS allowed origins (empty = all) |
| `geoip` | `mmdb_path` | none | Path to MaxMind GeoLite2-City.mmdb |
| `consent` | `mode` | `exempt` | Consent mode: `exempt`, `strict`, `notice` |
| `consent` | `daily_salt` | `true` | Daily-rotating IP hash salt |
| `lifecycle` | `flush_interval_secs` | `300` | Buffer flush interval (seconds) |
| `lifecycle` | `flush_max_rows` | `10000` | Max buffer rows before flush |
| `lifecycle` | `compaction_threshold_files` | `10` | Files per day to trigger compaction |
| `lifecycle` | `compact_interval_hours` | `24` | Compaction loop interval |
| `lifecycle.s3` | `bucket` | required | S3 bucket name |
| `lifecycle.s3` | `endpoint` | `""` | Custom endpoint for R2/MinIO |
| `lifecycle.s3` | `prefix` | `v1/` | Key prefix |
| `lifecycle.s3` | `region` | `us-east-1` | AWS region |

---

## CLI Configuration (~/.zzz/config.toml)

Created automatically by `zzz site add`.

```toml
[settings]
default_site = "mysite"
output_format = "table"

[sites.mysite]
name = "My Site"
domain = "example.com"
collector_url = "https://collector.example.com:3001"
api_key = "your-secret-key"
site_id = "example.com"

[sites.mysite.s3]
bucket = "your-bucket"
prefix = "v1/"
region = "us-east-1"

[sites.mysite.gsc]
property_url = "sc-domain:example.com"

[sites.mysite.bing]
api_key = "bing-key"
site_url = "https://example.com"

[sites.mysite.funnels.checkout]
name = "checkout"
steps = ["/cart", "/checkout", "/payment", "/thank-you"]
```

### Site Fields

| Field | Required | Description |
|-------|----------|-------------|
| `name` | yes | Human-readable name |
| `domain` | yes | Domain being tracked |
| `collector_url` | yes | URL of the zzz collector |
| `api_key` | yes | API key matching collector's `[auth].keys` |
| `s3.bucket` | yes | S3 bucket for syncing data |
| `s3.region` | no | S3 region (default: us-east-1) |
| `s3.prefix` | no | S3 key prefix (default: v1/) |
| `s3.endpoint` | no | Custom S3 endpoint for R2/MinIO |
| `site_id` | no | Site ID (defaults to domain) |
| `gsc.property_url` | no | Google Search Console property |
| `bing.api_key` | no | Bing Webmaster API key |

### Local Data Layout

```
~/.zzz/
  config.toml                  # CLI configuration
  tokens/                      # OAuth2 tokens
    mysite_gsc.json
  data/
    mysite/
      analytics.duckdb         # local DuckDB (query target)
      sync_state.json          # incremental sync tracking
```
