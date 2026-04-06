# CLI

The zzz CLI is the primary interface for querying analytics, managing sites, pulling webmaster data, and controlling data lifecycle. Every command supports `--format json` for agent/script consumption.

## Global Options

Every command accepts these global flags:

| Flag | Short | Default | Description |
|------|-------|---------|-------------|
| `--site <ALIAS>` | `-s` | default site | Site alias to operate on |
| `--format <FORMAT>` | `-f` | `table` | Output format: `table`, `json`, `csv` |
| `--verbose` | `-v` | off | Enable debug logging |

## Command Groups

| Command | Description |
|---------|-------------|
| `zzz serve` | Start the analytics collector server |
| `zzz site` | Manage registered sites |
| `zzz analytics` | Query analytics from collector |
| `zzz realtime` | Real-time analytics |
| `zzz gsc` | Google Search Console data |
| `zzz bing` | Bing Webmaster Tools data |
| `zzz combine` | Combine analytics with webmaster data |
| `zzz data` | Data lifecycle management |
| `zzz db` | Local database operations |
| `zzz export` | Export data |

## In This Section

- [Command Reference](reference.md) -- complete list of all commands and flags
- [Site Management](site-management.md) -- registering and managing sites
- [Output Formats](output-formats.md) -- JSON, table, and CSV output
