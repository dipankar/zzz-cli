# Sync

`zzz sync` downloads analytics data from S3 to a local DuckDB database for querying. All analytics commands query the local DB -- zero S3 API calls at query time.

## Usage

```bash
zzz sync [--site <ALIAS>] [--force]
```

| Flag | Description |
|------|-------------|
| `--site` | Site alias (defaults to default site) |
| `--force` | Full re-sync: truncate local DB and re-download everything |

## How It Works

1. Reads `manifest.json` from S3 (lists all Parquet partitions with date ranges)
2. Compares partition keys against the ones already imported (recorded in `~/.zzz/data/{alias}/sync_state.json`)
3. Downloads only partitions that have not been imported; a compacted file whose source files were all imported already is skipped without downloading
4. Verifies SHA-256 checksums
5. Inserts rows into the local DuckDB, ignoring rows whose `id` is already present, so re-running or resuming an interrupted sync never creates duplicates
6. Saves progress after every partition

## Incremental Sync

Sync is incremental by partition. Data flushed later on the same day as your last sync is picked up by the next sync. Compaction on S3 records which flush files each compacted file replaces, so already-imported data is not downloaded again.

```
Sync 1: imports flush files a, b, c
  (compaction merges a, b, c into x; flush file d arrives)
Sync 2: skips x (sources a, b, c already imported), imports d
```

The summary (partitions downloaded, rows imported, local row counts) is printed to stdout in the selected output format; progress goes to stderr.

## Force Re-Sync

```bash
zzz sync --force
```

Resets the sync state, truncates all local tables, and re-downloads everything from S3.

## Local Data Location

```
~/.zzz/data/{alias}/
  analytics.duckdb       # local DuckDB (query target)
  sync_state.json        # tracks last_synced_date + partition checksums
```
