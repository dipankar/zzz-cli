# Schema (Introspection)

`zzz schema` lets agents discover what dimensions, metrics, filters, tables, and commands are available. Returns self-describing metadata in the ResponseEnvelope format.

## Commands

### zzz schema dimensions

List all dimensions available for grouping in queries.

```bash
zzz schema dimensions --format json
```

Returns: name, DuckDB column, source table, description for each dimension (page, device_type, browser, os, country, referrer, utm_source, date, hour, etc.)

### zzz schema metrics

List all metrics available for aggregation.

```bash
zzz schema metrics --format json
```

Returns: name, unit, description, required table for each metric (views, unique_visitors, sessions, bounce_rate, avg_time_on_page, content_score, etc.)

### zzz schema filters

List filter operators with examples.

```bash
zzz schema filters --format json
```

Returns: operator name, description, JSON example (equals, not_equals, contains, regex, greater_than, etc.)

### zzz schema tables

Describe all DuckDB tables and their columns.

```bash
zzz schema tables --format json
```

Returns: table name, description, columns with types for request_logs, sessions, engagement_events, form_submissions, data_partitions, crawler_logs.

### zzz schema commands

List all CLI commands an agent can call, with descriptions and examples.

```bash
zzz schema commands --format json
```

This is the "tool manifest" -- an agent reads this to discover available capabilities.
