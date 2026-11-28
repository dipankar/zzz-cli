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
2. Compares against local `last_synced_date` in `~/.zzz/data/{alias}/sync_state.json`
3. Downloads only partitions with `date_end > last_synced_date`
4. Verifies SHA-256 checksums
5. Appends data into local DuckDB (never truncates already-synced data)
6. Updates `last_synced_date`

## Incremental Sync

Sync is incremental by date. If you synced through April 5th and new data exists for April 6th, only April 6th is downloaded. Compaction on S3 (merging small files into larger ones) is invisible to already-synced data.

```
Sync 1: downloads Apr 1-5 → last_synced_date = Apr 5
  (compaction merges Apr 1-3 files on S3)
Sync 2: downloads Apr 6+ only → ignores compacted Apr 1-3
```

## Force Re-Sync

```bash
zzz sync --force
```

Resets `last_synced_date`, truncates all local tables, and re-downloads everything from S3.

## Local Data Location

```
~/.zzz/data/{alias}/
  analytics.duckdb       # local DuckDB (query target)
  sync_state.json        # tracks last_synced_date + partition checksums
```
