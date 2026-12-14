# Google Search Console

!!! warning "Not yet implemented"
    The `zzz gsc` commands are placeholders in the current release and do not fetch any data yet. This page describes the planned design. zzz is not affiliated with or endorsed by Google.

zzz integrates with Google Search Console (GSC) to pull organic search performance data and combine it with your self-hosted analytics.

## Setup

### 1. Configure GSC in your site

Edit `~/.zzz/config.toml`:

```toml
[sites.mysite.gsc]
property_url = "sc-domain:example.com"
```

The `property_url` matches your GSC property:

- Domain property: `sc-domain:example.com`
- URL prefix property: `https://example.com`

### 2. Authenticate

```bash
zzz gsc auth
```

This opens your browser for Google OAuth2 consent. The scope requested is `webmasters.readonly` (read-only access).

After granting access, tokens are stored at `~/.zzz/tokens/mysite_gsc.json`.

For headless servers (no browser):

```bash
zzz gsc auth --manual
```

This prints a URL to visit manually. Paste the redirect URL back into the terminal.

### 3. Credentials

zzz needs OAuth2 client credentials. Set via environment variables:

```bash
export ZZZ_GSC_CLIENT_ID=your-client-id
export ZZZ_GSC_CLIENT_SECRET=your-client-secret
```

Or place them in `~/.zzz/gsc_credentials.json`:

```json
{
  "client_id": "your-client-id",
  "client_secret": "your-client-secret"
}
```

To get client credentials, create an OAuth2 application in the [Google Cloud Console](https://console.cloud.google.com/apis/credentials).

## Usage

### Overview

```bash
zzz gsc overview [--range 30d]
```

### Top Pages

```bash
zzz gsc pages [--range 30d]
```

Shows pages ranked by clicks with impressions, CTR, and average position.

### Top Queries

```bash
zzz gsc queries [--range 30d] [--limit 100]
```

Shows search queries driving traffic with clicks, impressions, CTR, and position.

### Pull to Local Cache

```bash
zzz gsc pull [--range 30d]
```

Downloads GSC data and stores it in the local DuckDB cache at `~/.zzz/data/mysite.duckdb`. This enables offline analysis and combining with collector data.

## Combining with Analytics

After pulling both GSC and collector data:

```bash
zzz analytics pull
zzz gsc pull
zzz combine pages --range 30d
```

The combined view joins by page URL path, showing:

- Site views + unique visitors (from collector)
- Google clicks + impressions + CTR + position (from GSC)

## GSC API Data

zzz pulls from the [Search Analytics API](https://developers.google.com/webmaster-tools/v1/api_reference_index):

| Metric | Description |
|--------|-------------|
| Clicks | Times a user clicked through to your site |
| Impressions | Times your URL appeared in search results |
| CTR | Click-through rate (clicks / impressions) |
| Position | Average position in search results |

Data is available with dimensions: query, page, country, device, date.

!!! note
    GSC integration is currently in development. The commands and configuration are defined, but the API client implementation is being finalized.
