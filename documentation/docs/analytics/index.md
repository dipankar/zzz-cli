# Analytics

zzz provides GA4-level analytics querying through multiple interfaces:

- **Pre-built reports** -- `zzz analytics overview`, `pages`, `referrers`, `devices`, `countries`
- **Structured queries** -- GA4-style JSON queries with dimensions, metrics, and filters
- **Raw SQL** -- direct DuckDB SQL for maximum flexibility
- **Real-time** -- active users and pages in the last 5 minutes
- **Funnel analysis** -- conversion tracking across page sequences

All analytics commands work by querying the remote collector via its API. Data can also be pulled to a local cache for offline analysis.

## Quick Examples

```bash
# Traffic overview (last 30 days)
zzz analytics overview

# Top pages as JSON
zzz analytics pages --format json --range 7d --limit 20

# Device breakdown
zzz analytics devices

# Real-time
zzz realtime

# Funnel: home → pricing → signup
zzz analytics funnel --steps /,/pricing,/signup

# Raw SQL
zzz analytics sql "SELECT referrer_domain, COUNT(*) c FROM request_logs WHERE is_bot=false GROUP BY 1 ORDER BY c DESC LIMIT 10"
```

## In This Section

- [Reports](overview.md) -- pre-built analytics reports
- [Query Engine](query-engine.md) -- GA4-style structured queries
- [Real-Time](realtime.md) -- live active users
- [Funnel Analysis](funnel.md) -- conversion funnels
- [SQL Queries](sql.md) -- direct DuckDB SQL
