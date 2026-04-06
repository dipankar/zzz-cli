# Output Formats

Every zzz command that produces data supports three output formats, controlled by the `--format` flag.

## Table (default)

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

## Agent Usage

For agent and script consumption, always use `--format json`. This ensures structured output that can be parsed reliably:

```bash
# Pipe to jq
zzz analytics overview --format json | jq '.total_pageviews'

# Use in scripts
VIEWS=$(zzz analytics overview --format json | jq -r '.total_pageviews')
```
