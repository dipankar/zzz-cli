# Bing Webmaster Tools

!!! warning "Not yet implemented"
    The `zzz bing` commands are placeholders in the current release and do not fetch any data yet. This page describes the planned design. zzz is not affiliated with or endorsed by Microsoft.

zzz integrates with Bing Webmaster Tools to pull Bing search performance data.

## Setup

### 1. Get an API Key

Obtain your API key from the [Bing Webmaster Tools portal](https://www.bing.com/webmasters/).

### 2. Configure

Edit `~/.zzz/config.toml`:

```toml
[sites.mysite.bing]
api_key = "your-bing-webmaster-api-key"
site_url = "https://example.com"
```

No OAuth2 required -- Bing uses a simple API key.

## Usage

### Overview

```bash
zzz bing overview [--range 30d]
```

### Top Pages

```bash
zzz bing pages [--range 30d]
```

### Pull to Local Cache

```bash
zzz bing pull [--range 30d]
```

## Combining with Other Data

```bash
zzz analytics pull
zzz gsc pull
zzz bing pull
zzz combine pages --range 30d
```

The combined view includes Bing clicks and impressions alongside Google and collector data.

## Bing API Data

| Endpoint | Data |
|----------|------|
| GetQueryStats | Search queries with clicks, impressions, position |
| GetPageStats | Pages with traffic data |
| GetCrawlStats | Crawl activity and errors |

!!! note
    Bing integration is currently in development. The commands and configuration are defined, but the API client implementation is being finalized.
