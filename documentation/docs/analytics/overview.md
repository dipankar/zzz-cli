# Analytics Reports

Pre-built reports provide quick access to common analytics views.

## Overview

```bash
zzz analytics overview [--range 30d]
```

Shows:

- Total page views and unique visitors
- Top 10 pages by views
- Top 10 referrers
- Device breakdown (desktop/mobile/tablet/bot)
- Daily traffic chart data

## Top Pages

```bash
zzz analytics pages [--range 30d] [--limit 50]
```

Pages ranked by view count with unique visitor counts.

## Top Referrers

```bash
zzz analytics referrers [--range 30d]
```

Referring domains ranked by frequency.

## Device Breakdown

```bash
zzz analytics devices [--range 30d]
```

Traffic split by device type: desktop, mobile, tablet, bot.

## Country Breakdown

```bash
zzz analytics countries [--range 30d]
```

Traffic by country code. Country detection uses CDN headers (Cloudflare `CF-IPCountry`, Vercel `X-Vercel-IP-Country`).

## Range Syntax

All reports accept a `--range` flag:

| Value | Period |
|-------|--------|
| `7d` | Last 7 days |
| `30d` | Last 30 days (default) |
| `90d` | Last 90 days |
| `1y` | Last year |
| `{n}d` | Last n days |
