# Data Management

zzz stores all analytics data in DuckDB, a high-performance analytical database. This section covers the database schema, data lifecycle management, and archival to object stores.

## Overview

Data flows through three stages:

1. **Active** -- recent data in `analytics.duckdb`, fast to query
2. **Partitioned** -- older data split into time-bounded DuckDB files (e.g., `2025-Q4.duckdb`)
3. **Archived** -- partitions compressed and uploaded to S3-compatible storage

## Storage Layout

```
data/
  analytics.duckdb              # active data
  analytics.duckdb.wal          # write-ahead log
  archive/                      # partitioned data
    2025-Q4.duckdb              # Oct-Dec 2025
    2026-Q1.duckdb              # Jan-Mar 2026
```

## Commands

```bash
zzz data status                 # view partition info + storage usage
zzz data compact                # vacuum and optimize
zzz data split --before 90      # split data older than 90 days
zzz data archive --partition ID # push to S3
zzz data restore --partition ID # pull from S3
zzz data delete --partition ID  # permanently delete
```

## In This Section

- [Schema Reference](schema.md) -- DuckDB table and column documentation
- [Data Lifecycle](lifecycle.md) -- compaction, splitting, archival flow
- [S3 Archival](s3-archival.md) -- setting up S3-compatible object store
