# Roadmap

## Implemented

- [x] Analytics collector (sidecar server)
- [x] analytics.js tracking script (page views, scroll, time, clicks)
- [x] Server-side request logging with user agent parsing
- [x] Multi-site support (site_id on all tables)
- [x] DuckDB storage with comprehensive schema
- [x] GA4-style structured query engine (dimensions, metrics, filters)
- [x] Raw SQL query support
- [x] Real-time analytics endpoint
- [x] Funnel analysis
- [x] CLI with full command tree
- [x] Multi-site registry (~/.zzz/config.toml)
- [x] JSON/table/CSV output formats
- [x] Bearer token authentication
- [x] CORS configuration
- [x] IP hashing (SHA-256, privacy-first)
- [x] Data compaction (CHECKPOINT + VACUUM)

## In Progress

- [ ] Google Search Console API client (OAuth2 flow + data pull)
- [ ] Bing Webmaster Tools API client
- [ ] Data combining (JOIN collector + GSC + Bing by page URL)
- [ ] Data splitting into time-bounded partitions
- [ ] S3-compatible archival (upload, restore, auto-archive)
- [ ] Session materialization (derive sessions table from request_logs)
- [ ] Local DuckDB caching for offline analysis

## Planned

### SEO Keyword Tools

Future integrations for comprehensive SEO analytics:

- [ ] **Ahrefs API** -- keyword rankings, backlinks, domain rating
- [ ] **SEMrush API** -- keyword research, competitor analysis, position tracking
- [ ] **Moz API** -- domain authority, link metrics, page authority

Each integration will follow the same pattern: `client/<source>.rs`, `commands/<source>.rs`, local cache table in DuckDB.

### Analytics Enhancements

- [ ] Cohort analysis (retention by first-visit cohort)
- [ ] User segmentation (new vs returning, by device, by country)
- [ ] Goal/conversion tracking
- [ ] A/B test analysis support
- [ ] Automated anomaly detection (traffic spikes/drops)
- [ ] Email/Slack alerts for anomalies

### Data Features

- [ ] Parquet export format
- [ ] Cross-site queries (join data from multiple sites)
- [ ] Data retention policies (auto-delete after N days)
- [ ] Incremental pull (only fetch new data since last pull)

### Developer Experience

- [ ] `zzz init` -- interactive project setup
- [ ] npm package (`@zzz/astro`) for Astro integration
- [ ] Pre-built Grafana dashboard templates
- [ ] OpenTelemetry export
