# Command Reference

Complete reference for all zzz CLI commands.

## zzz serve

Start the analytics collector server.

```bash
zzz serve [--config <PATH>]
```

| Flag | Default | Description |
|------|---------|-------------|
| `--config`, `-c` | `zzz.toml` | Path to collector config file |

---

## zzz site

Manage registered sites.

### zzz site add

```bash
zzz site add <ALIAS> \
  --name <NAME> \
  --domain <DOMAIN> \
  --collector-url <URL> \
  --api-key <KEY>
```

### zzz site remove

```bash
zzz site remove <ALIAS>
```

### zzz site list

```bash
zzz site list [--format json]
```

### zzz site switch

```bash
zzz site switch <ALIAS>
```

### zzz site status

```bash
zzz site status [--site <ALIAS>]
```

---

## zzz analytics

Query analytics from the collector.

### zzz analytics overview

```bash
zzz analytics overview [--range 30d]
```

### zzz analytics pages

```bash
zzz analytics pages [--range 30d] [--limit 50]
```

### zzz analytics referrers

```bash
zzz analytics referrers [--range 30d]
```

### zzz analytics devices

```bash
zzz analytics devices [--range 30d]
```

### zzz analytics countries

```bash
zzz analytics countries [--range 30d]
```

### zzz analytics funnel

```bash
zzz analytics funnel --steps /,/pricing,/signup,/thank-you [--range 30d]
```

Steps are comma-separated page paths.

### zzz analytics query

```bash
zzz analytics query '<JSON>'
```

Pass a GA4-style structured query as JSON. See [Query Engine](../analytics/query-engine.md).

### zzz analytics sql

```bash
zzz analytics sql '<SQL>'
```

Execute raw DuckDB SQL against the collector's database. See [SQL Queries](../analytics/sql.md).

### zzz analytics pull

```bash
zzz analytics pull [--range 30d]
```

Cache collector analytics to local DuckDB.

---

## zzz realtime

```bash
zzz realtime [--site <ALIAS>]
```

Show real-time active users and pages.

---

## zzz gsc

Google Search Console integration.

### zzz gsc auth

```bash
zzz gsc auth [--manual]
```

Authenticate with Google Search Console via OAuth2. Use `--manual` on headless servers.

### zzz gsc overview / pages / queries

```bash
zzz gsc overview [--range 30d]
zzz gsc pages [--range 30d]
zzz gsc queries [--range 30d] [--limit 100]
```

### zzz gsc pull

```bash
zzz gsc pull [--range 30d]
```

---

## zzz bing

Bing Webmaster Tools integration.

### zzz bing overview / pages

```bash
zzz bing overview [--range 30d]
zzz bing pages [--range 30d]
```

### zzz bing pull

```bash
zzz bing pull [--range 30d]
```

---

## zzz combine

Combine data from all sources.

### zzz combine pages / overview

```bash
zzz combine pages [--range 30d]
zzz combine overview [--range 30d]
```

---

## zzz sync

Sync analytics data from S3 to local DuckDB.

```bash
zzz sync [--force]
```

See [Sync](sync.md) for details on incremental date-based sync.

---

## zzz insights

Content optimization insights (pre-built analytics for agents).

```bash
zzz insights top-content [--range 30d] [--limit 20] [--compare]
zzz insights underperforming [--range 30d] [--limit 20]
zzz insights trending [--range 7d] [--limit 20]
zzz insights declining [--range 7d] [--limit 20]
zzz insights engagement [--range 30d] [--path /blog/post]
zzz insights sources [--range 30d] [--limit 20]
zzz insights conversions [--range 30d] [--limit 20]
zzz insights crawl-health [--range 30d] [--limit 20]
zzz insights compare --current 7d --previous 7d
```

---

## zzz funnel

Saved funnel management and sequential analysis.

```bash
zzz funnel create <name> --steps /a,/b,/c
zzz funnel list
zzz funnel run <name> [--range 30d]
zzz funnel delete <name>
```

See [Funnel Management](funnel.md) for details.

---

## zzz schema

Discover available dimensions, metrics, tables, and commands.

```bash
zzz schema dimensions [--format json]
zzz schema metrics [--format json]
zzz schema filters [--format json]
zzz schema tables [--format json]
zzz schema commands [--format json]
```

See [Schema](schema-cmd.md) for details.

---

## zzz ingest

Ingest web server logs (optional).

```bash
zzz ingest <LOGFILE> --site-id <DOMAIN> [--log-format auto|combined|json] [--watch]
```

See [Log Ingestion](ingest.md) for details.

---

## zzz data

Data lifecycle management on S3.

```bash
zzz data status                        # storage and partition info
zzz data compact                       # merge small Parquet files on S3
zzz data split [--before 90]           # split old data into partitions
zzz data archive --partition 2025-Q4   # push partition to S3
zzz data restore --partition 2025-Q4   # pull partition from S3
zzz data delete --partition 2025-Q4    # permanently delete
zzz data erase --ip-hash <HASH> --confirm  # GDPR right to erasure
zzz data erase --session-id <ID> --confirm
```

---

## zzz db

Local database operations.

```bash
zzz db stats                           # local cache stats
zzz db compact                         # vacuum local DuckDB
zzz db clear [--source analytics]      # clear cached data
```

---

## zzz export

Export data from local cache.

```bash
zzz export [--source analytics|gsc|bing|combined] \
           [--export-format json|csv|parquet] \
           [--output file.json]
```
