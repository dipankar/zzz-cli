# Output Formats

Every zzz command that produces data supports three output formats, controlled by the `--format` flag (or the `ZZZ_FORMAT` environment variable).

If no format is given (flag, `ZZZ_FORMAT`, or `settings.output_format` in `~/.zzz/config.toml`), zzz prints a **table when stdout is a terminal and JSON when it is piped or redirected**, so agents and scripts get JSON by default.

Only the result is written to stdout. Progress messages, logs and errors go to stderr.

## Table

Human-readable tables using box-drawing characters.

```bash
zzz analytics pages --range 7d
```

```
 page                    | views | unique_visitors
 /blog/rust-async-guide  | 3421  | 2100
 /blog/duckdb-tutorial   | 2890  | 1756
 /                       | 2456  | 1890
```

## JSON

Machine-readable JSON. Ideal for piping to `jq`, feeding to AI agents, or integrating with other tools.

```bash
zzz analytics pages --range 7d --format json
```

```json
{
  "rows": [
    { "page": "/blog/rust-async-guide", "views": 3421, "unique_visitors": 2100 },
    { "page": "/blog/duckdb-tutorial", "views": 2890, "unique_visitors": 1756 }
  ],
  "total_rows": 2,
  "query_time_ms": 8
}
```

## CSV

Comma-separated values. Ideal for spreadsheets and data tools.

```bash
zzz analytics pages --range 7d --format csv
```

```
page,views,unique_visitors
/blog/rust-async-guide,3421,2100
/blog/duckdb-tutorial,2890,1756
/,2456,1890
```

## Setting a Default

Set the default format in `~/.zzz/config.toml`:

```toml
[settings]
output_format = "json"
```

Or override per-command with `--format`.

## Errors and Exit Codes

When the output format is JSON, a failing command prints exactly one JSON object on stderr:

```json
{"error": {"code": "not_found", "message": "Not found: Site 'blog' not found", "hint": "..."}}
```

`hint` is optional. In table/CSV mode the same information is printed as `error: ...` / `hint: ...` lines.

| Exit code | Meaning | `error.code` values |
|-----------|---------|---------------------|
| 0 | Success | |
| 1 | General / API error, or command not implemented yet | `error`, `s3`, `sync`, `database`, `io`, `json`, `query`, `http`, `bad_request`, `not_implemented` |
| 2 | Usage error (bad arguments, no site selected) | `usage` |
| 3 | Auth or configuration error (HTTP 401/403, rejected S3 credentials, invalid config) | `auth`, `config` |
| 4 | Not found (unknown site or funnel, HTTP 404, missing S3 object) | `not_found` |
| 5 | Rate limited (HTTP 429, S3 SlowDown) | `rate_limited` |
| 6 | Network error or timeout | `network` |

Argument parsing errors are reported by the argument parser in plain text, also with exit code 2.

## Agent Usage

For agent and script consumption, use `--format json` (the default when stdout is not a terminal). This ensures structured output that can be parsed reliably:

```bash
# Pipe to jq
zzz analytics overview --format json | jq '.total_pageviews'

# Use in scripts
VIEWS=$(zzz analytics overview --format json | jq -r '.total_pageviews')
```
