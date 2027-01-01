# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

No version has been tagged yet. The current state of the project:

### Added

- `zzz` CLI and collector sidecar in a single Rust binary: the collector buffers events and writes Parquet to S3, R2, MinIO or DO Spaces; the CLI syncs it into a local DuckDB file.
- Incremental `zzz sync` that selects partitions by key, verifies SHA-256 checksums, de-duplicates rows and reports a JSON summary.
- Structured queries (dimensions, metrics, filters), funnels, real-time views, raw SQL and content insights.
- `zzz schema` so agents can discover dimensions, metrics, tables and commands.
- Multi-site support with per-site S3 prefixes and local databases.
- Optional MaxMind GeoLite2 lookup with CDN header fallback, and optional nginx/Caddy/Apache log ingestion.
- `zzz data erase` to delete rows by IP hash or session ID.
- JSON output by default when piped, JSON errors and documented exit codes.

### Fixed

- `zzz ingest --log-format json` now reads Caddy's nested request fields and header arrays, stores query strings separately and skips entries with missing or invalid timestamps (#20).

### Security

- Collector validates ingestion input and hashes IP addresses with a keyed, daily-rotating salt; raw IPs are never stored.
- Collector flushes its buffer durably, retries S3 writes and updates manifests safely.
- Hardened the analytics SQL endpoint.
- Updated dependencies with security advisories (rustls, rustls-webpki, rand, tar, quinn-proto, openssl), and upgraded the AWS SDK, dropping its legacy TLS connector.

[Unreleased]: https://github.com/dipankar/zzz-cli/commits/main
