# Multi-Site Setup

zzz supports managing analytics for multiple sites from a single CLI installation.

## Architecture

There are two approaches to multi-site:

### Single Collector, Multiple Sites

One collector instance tracks multiple domains. The `site_id` column in DuckDB distinguishes between sites. This is the simplest setup.

```
site-a.com ──┐
             ├──► zzz collector ──► analytics.duckdb (site_id column)
site-b.com ──┘
```

### Multiple Collectors

Each site runs its own collector. The CLI connects to each one independently.

```
site-a.com ──► collector-a (port 3001)
site-b.com ──► collector-b (port 3002)
```

## CLI Configuration

Register each site in `~/.zzz/config.toml`:

```toml
[settings]
default_site = "prod"

[sites.prod]
name = "Production Site"
domain = "example.com"
collector_url = "https://collector.example.com:3001"
api_key = "key-1"

[sites.prod.gsc]
property_url = "sc-domain:example.com"

[sites.staging]
name = "Staging"
domain = "staging.example.com"
collector_url = "https://collector.example.com:3001"
api_key = "key-1"

[sites.blog]
name = "Blog"
domain = "blog.example.com"
collector_url = "https://blog-collector.example.com:3001"
api_key = "key-2"
```

## Querying Across Sites

Use the `--site` flag to target a specific site:

```bash
# Query production
zzz analytics overview

# Query staging
zzz --site staging analytics overview

# Query blog
zzz --site blog analytics pages
```

## Site Management Commands

```bash
# Add a new site
zzz site add blog \
  --name "Tech Blog" \
  --domain blog.example.com \
  --collector-url https://collector.example.com:3001 \
  --api-key key-1

# List all sites
zzz site list

# Switch default
zzz site switch blog

# Check connectivity
zzz site status
zzz --site staging site status

# Remove a site
zzz site remove staging
```

## Local Data

Each site gets its own local DuckDB cache:

```
~/.zzz/
  config.toml
  data/
    prod.duckdb           # cached data for "prod"
    blog.duckdb           # cached data for "blog"
  tokens/
    prod_gsc.json         # GSC tokens for "prod"
```

## Single Collector Tips

When using a single collector for multiple sites:

1. All sites share the same API key
2. Query endpoints accept `?site_id=` to filter
3. The CLI automatically sends the site's `domain` as the `site_id` filter
4. Configure CORS to allow all tracked origins:

```toml
[cors]
allowed_origins = [
  "https://example.com",
  "https://staging.example.com",
  "https://blog.example.com"
]
```
