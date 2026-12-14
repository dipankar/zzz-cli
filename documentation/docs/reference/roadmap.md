# Roadmap

## Implemented

- [x] Analytics collector (sidecar server) with S3-backed Parquet storage
- [x] Buffer → flush → S3 pipeline
- [x] Parquet compaction (daily + monthly merging)
- [x] Incremental date-based sync (`zzz sync`)
- [x] analytics.js tracking (page views, scroll, time, clicks)
- [x] Server-side request logging with user agent parsing
- [x] Multi-site support (per-site S3 prefixes, per-site local DuckDB)
- [x] GA4-style structured query engine (dimensions, metrics, filters)
- [x] Raw SQL query support
- [x] Real-time analytics endpoint
- [x] Content optimization insights (`zzz insights` — 9 subcommands)
- [x] Content scoring (composite 0-100 score)
- [x] Schema introspection (`zzz schema` — dimensions, metrics, tables, commands)
- [x] Saved funnel management (`zzz funnel` — create, run, delete)
- [x] Sequential session-based funnel analysis
- [x] ResponseEnvelope (self-describing JSON output for agents)
- [x] GeoIP (MaxMind GeoLite2 with CDN header fallback)
- [x] Privacy-minded defaults (daily-rotating IP salt, no cookies)
- [x] Consent modes (exempt, strict, notice) with banner
- [x] Data erasure (`zzz data erase` — GDPR right to erasure)
- [x] Log ingestion (`zzz ingest` — nginx/Caddy/Apache)
- [x] JSON/table/CSV output formats
- [x] Bearer token authentication
- [x] CORS configuration
- [x] S3-compatible storage (AWS, R2, MinIO, DO Spaces)
- [x] Manifest-based sync (SHA-256 checksums)

## In Progress

- [ ] Google Search Console API client (OAuth2 flow + data pull)
- [ ] Bing Webmaster Tools API client
- [ ] Data combining (JOIN collector + GSC + Bing by page URL)
- [ ] Session materialization (derive sessions table from request_logs)

## Planned

### SEO Keyword Tools

- [ ] Ahrefs API — keyword rankings, backlinks, domain rating
- [ ] SEMrush API — keyword research, competitor analysis
- [ ] Moz API — domain authority, link metrics

### Analytics Enhancements

- [ ] Cohort analysis (retention by first-visit cohort)
- [ ] User segmentation (new vs returning, by device, by country)
- [ ] Goal/conversion tracking
- [ ] Automated anomaly detection (traffic spikes/drops)

### Developer Experience

- [ ] `zzz init` — interactive project setup
- [ ] npm package (`@zzz/astro`) for Astro integration
- [ ] Pre-built Grafana dashboard templates
