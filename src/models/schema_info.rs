use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionInfo {
    pub name: String,
    pub column: String,
    pub table: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricInfo {
    pub name: String,
    pub unit: String,
    pub description: String,
    pub requires_table: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterInfo {
    pub operator: String,
    pub description: String,
    pub example: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableInfo {
    pub name: String,
    pub description: String,
    pub columns: Vec<ColumnInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandInfo {
    pub command: String,
    pub description: String,
    pub example: String,
}

/// Static catalog of available dimensions
pub fn dimensions() -> Vec<DimensionInfo> {
    vec![
        DimensionInfo {
            name: "page".into(),
            column: "path".into(),
            table: "request_logs".into(),
            description: "URL path of the page".into(),
        },
        DimensionInfo {
            name: "device_type".into(),
            column: "device_type".into(),
            table: "request_logs".into(),
            description: "Device category: desktop, mobile, tablet, bot".into(),
        },
        DimensionInfo {
            name: "browser".into(),
            column: "browser".into(),
            table: "request_logs".into(),
            description: "Browser name (Chrome, Firefox, Safari, etc.)".into(),
        },
        DimensionInfo {
            name: "os".into(),
            column: "os".into(),
            table: "request_logs".into(),
            description: "Operating system (Windows, macOS, Linux, iOS, Android)".into(),
        },
        DimensionInfo {
            name: "country".into(),
            column: "country_code".into(),
            table: "request_logs".into(),
            description: "ISO country code from CDN headers".into(),
        },
        DimensionInfo {
            name: "referrer".into(),
            column: "referrer_domain".into(),
            table: "request_logs".into(),
            description: "Referring domain".into(),
        },
        DimensionInfo {
            name: "utm_source".into(),
            column: "utm_source".into(),
            table: "request_logs".into(),
            description: "UTM campaign source".into(),
        },
        DimensionInfo {
            name: "utm_medium".into(),
            column: "utm_medium".into(),
            table: "request_logs".into(),
            description: "UTM campaign medium".into(),
        },
        DimensionInfo {
            name: "utm_campaign".into(),
            column: "utm_campaign".into(),
            table: "request_logs".into(),
            description: "UTM campaign name".into(),
        },
        DimensionInfo {
            name: "date".into(),
            column: "DATE_TRUNC('day', timestamp)".into(),
            table: "request_logs".into(),
            description: "Date (day granularity)".into(),
        },
        DimensionInfo {
            name: "hour".into(),
            column: "EXTRACT(HOUR FROM timestamp)".into(),
            table: "request_logs".into(),
            description: "Hour of day (0-23)".into(),
        },
        DimensionInfo {
            name: "day_of_week".into(),
            column: "EXTRACT(DOW FROM timestamp)".into(),
            table: "request_logs".into(),
            description: "Day of week (0=Sunday)".into(),
        },
        DimensionInfo {
            name: "is_bot".into(),
            column: "is_bot".into(),
            table: "request_logs".into(),
            description: "Whether request is from a bot/crawler".into(),
        },
        DimensionInfo {
            name: "source".into(),
            column: "source".into(),
            table: "request_logs".into(),
            description: "Data source: collector, log_ingest".into(),
        },
        DimensionInfo {
            name: "entry_page".into(),
            column: "entry_page".into(),
            table: "sessions".into(),
            description: "First page of session (landing page)".into(),
        },
        DimensionInfo {
            name: "exit_page".into(),
            column: "exit_page".into(),
            table: "sessions".into(),
            description: "Last page of session".into(),
        },
    ]
}

/// Static catalog of available metrics
pub fn metrics() -> Vec<MetricInfo> {
    vec![
        MetricInfo { name: "views".into(), unit: "count".into(), description: "Total page views".into(), requires_table: "request_logs".into() },
        MetricInfo { name: "unique_visitors".into(), unit: "count".into(), description: "Unique visitors (by IP hash)".into(), requires_table: "request_logs".into() },
        MetricInfo { name: "sessions".into(), unit: "count".into(), description: "Total sessions".into(), requires_table: "sessions".into() },
        MetricInfo { name: "avg_session_duration".into(), unit: "seconds".into(), description: "Average session duration".into(), requires_table: "sessions".into() },
        MetricInfo { name: "bounce_rate".into(), unit: "percentage".into(), description: "Percentage of single-page sessions".into(), requires_table: "sessions".into() },
        MetricInfo { name: "pages_per_session".into(), unit: "count".into(), description: "Average pages viewed per session".into(), requires_table: "sessions".into() },
        MetricInfo { name: "avg_time_on_page".into(), unit: "seconds".into(), description: "Average seconds spent on page".into(), requires_table: "engagement_events".into() },
        MetricInfo { name: "avg_scroll_depth".into(), unit: "percentage".into(), description: "Average scroll depth percentage".into(), requires_table: "engagement_events".into() },
        MetricInfo { name: "form_submissions".into(), unit: "count".into(), description: "Number of form submissions".into(), requires_table: "form_submissions".into() },
        MetricInfo { name: "avg_response_time".into(), unit: "milliseconds".into(), description: "Average server response time".into(), requires_table: "request_logs".into() },
        MetricInfo { name: "content_score".into(), unit: "score".into(), description: "Composite 0-100 score: views (25%) + visitors (15%) + time (25%) + scroll (15%) + conversions (20%)".into(), requires_table: "computed".into() },
    ]
}

/// Static catalog of filter operators
pub fn filters() -> Vec<FilterInfo> {
    vec![
        FilterInfo {
            operator: "equals".into(),
            description: "Exact match".into(),
            example: r#"{"dimension":"device_type","operator":"equals","value":"desktop"}"#.into(),
        },
        FilterInfo {
            operator: "not_equals".into(),
            description: "Not equal".into(),
            example: r#"{"dimension":"is_bot","operator":"not_equals","value":"true"}"#.into(),
        },
        FilterInfo {
            operator: "contains".into(),
            description: "Substring match".into(),
            example: r#"{"dimension":"page","operator":"contains","value":"/blog/"}"#.into(),
        },
        FilterInfo {
            operator: "not_contains".into(),
            description: "Does not contain substring".into(),
            example: r#"{"dimension":"page","operator":"not_contains","value":"/admin"}"#.into(),
        },
        FilterInfo {
            operator: "regex".into(),
            description: "Regular expression match".into(),
            example: r#"{"dimension":"page","operator":"regex","value":"^/blog/.*"}"#.into(),
        },
        FilterInfo {
            operator: "greater_than".into(),
            description: "Greater than".into(),
            example: r#"{"dimension":"views","operator":"greater_than","value":"100"}"#.into(),
        },
        FilterInfo {
            operator: "less_than".into(),
            description: "Less than".into(),
            example: r#"{"dimension":"views","operator":"less_than","value":"1000"}"#.into(),
        },
    ]
}

/// Static catalog of DuckDB tables
pub fn tables() -> Vec<TableInfo> {
    vec![
        TableInfo {
            name: "request_logs".into(),
            description: "Server-side HTTP request data. One row per request.".into(),
            columns: vec![
                col("id", "UUID", "Primary key"),
                col("site_id", "VARCHAR", "Domain being tracked"),
                col("timestamp", "TIMESTAMPTZ", "Request timestamp"),
                col("method", "VARCHAR", "HTTP method"),
                col("path", "VARCHAR", "URL path"),
                col("query_string", "VARCHAR", "URL query parameters"),
                col("ip_hash", "VARCHAR", "SHA-256 hash of client IP"),
                col("user_agent", "VARCHAR", "Raw user agent string"),
                col("browser", "VARCHAR", "Parsed browser name"),
                col("os", "VARCHAR", "Parsed operating system"),
                col(
                    "device_type",
                    "VARCHAR",
                    "desktop, mobile, tablet, bot, unknown",
                ),
                col("is_bot", "BOOLEAN", "Whether request is from a bot"),
                col("referrer_domain", "VARCHAR", "Referring domain"),
                col("utm_source", "VARCHAR", "UTM source parameter"),
                col("utm_medium", "VARCHAR", "UTM medium parameter"),
                col("utm_campaign", "VARCHAR", "UTM campaign name"),
                col("country_code", "VARCHAR", "ISO country code"),
                col("status_code", "SMALLINT", "HTTP response status"),
                col("response_time_ms", "INTEGER", "Server response time in ms"),
                col("response_size_bytes", "BIGINT", "Response body size"),
                col("source", "VARCHAR", "Data source: collector, log_ingest"),
            ],
        },
        TableInfo {
            name: "engagement_events".into(),
            description: "Client-side events from analytics.js (scroll, time, clicks).".into(),
            columns: vec![
                col("id", "UUID", "Primary key"),
                col("site_id", "VARCHAR", "Domain"),
                col("session_id", "VARCHAR", "Client session ID"),
                col("page_path", "VARCHAR", "Page where event occurred"),
                col(
                    "event_type",
                    "VARCHAR",
                    "Event type: pageview, scroll_depth, time_on_page, link_click, external_click",
                ),
                col("event_data", "JSON", "Event-specific payload"),
                col("timestamp", "TIMESTAMPTZ", "Event timestamp"),
            ],
        },
        TableInfo {
            name: "sessions".into(),
            description: "Materialized session data derived from request_logs.".into(),
            columns: vec![
                col("session_id", "VARCHAR", "Session identifier"),
                col("site_id", "VARCHAR", "Domain"),
                col("first_seen", "TIMESTAMPTZ", "Session start"),
                col("last_seen", "TIMESTAMPTZ", "Last activity"),
                col("page_count", "INTEGER", "Pages viewed"),
                col("entry_page", "VARCHAR", "Landing page"),
                col("exit_page", "VARCHAR", "Exit page"),
                col("duration_seconds", "INTEGER", "Session duration"),
                col("is_bounce", "BOOLEAN", "Single-page session"),
            ],
        },
        TableInfo {
            name: "form_submissions".into(),
            description: "Form submission data.".into(),
            columns: vec![
                col("id", "UUID", "Primary key"),
                col("site_id", "VARCHAR", "Domain"),
                col("form_id", "VARCHAR", "Form identifier"),
                col("page_path", "VARCHAR", "Page with the form"),
                col("form_data", "JSON", "Submitted form fields"),
                col("timestamp", "TIMESTAMPTZ", "Submission time"),
            ],
        },
        TableInfo {
            name: "crawler_logs".into(),
            description: "View: all bot/crawler requests from request_logs.".into(),
            columns: vec![col(
                "*",
                "*",
                "Same columns as request_logs, filtered to is_bot = true",
            )],
        },
    ]
}

/// Static catalog of CLI commands an agent can call
pub fn commands() -> Vec<CommandInfo> {
    vec![
        CommandInfo { command: "zzz analytics overview".into(), description: "Traffic overview dashboard".into(), example: "zzz analytics overview --range 30d --format json".into() },
        CommandInfo { command: "zzz analytics pages".into(), description: "Top pages by views".into(), example: "zzz analytics pages --range 7d --limit 20 --format json".into() },
        CommandInfo { command: "zzz analytics referrers".into(), description: "Top referring domains".into(), example: "zzz analytics referrers --range 30d --format json".into() },
        CommandInfo { command: "zzz analytics devices".into(), description: "Traffic by device type".into(), example: "zzz analytics devices --format json".into() },
        CommandInfo { command: "zzz analytics countries".into(), description: "Traffic by country".into(), example: "zzz analytics countries --format json".into() },
        CommandInfo { command: "zzz analytics funnel".into(), description: "Conversion funnel analysis".into(), example: "zzz analytics funnel --steps /,/pricing,/signup --format json".into() },
        CommandInfo { command: "zzz analytics query".into(), description: "Structured GA4-style query".into(), example: r#"zzz analytics query '{"dimensions":["page"],"metrics":["views"],"date_range":{"start":"2026-03-01","end":"2026-04-01"}}' --format json"#.into() },
        CommandInfo { command: "zzz analytics sql".into(), description: "Raw DuckDB SQL query".into(), example: r#"zzz analytics sql "SELECT path, COUNT(*) FROM request_logs GROUP BY 1 ORDER BY 2 DESC LIMIT 10" --format json"#.into() },
        CommandInfo { command: "zzz insights top-content".into(), description: "Top content ranked by composite score (views + engagement + conversions)".into(), example: "zzz insights top-content --range 30d --format json".into() },
        CommandInfo { command: "zzz insights underperforming".into(), description: "High-traffic pages with low engagement".into(), example: "zzz insights underperforming --range 30d --format json".into() },
        CommandInfo { command: "zzz insights trending".into(), description: "Content with biggest growth vs previous period".into(), example: "zzz insights trending --range 7d --format json".into() },
        CommandInfo { command: "zzz insights declining".into(), description: "Content with biggest decline vs previous period".into(), example: "zzz insights declining --range 7d --format json".into() },
        CommandInfo { command: "zzz insights engagement".into(), description: "Engagement analysis per page (time, scroll, clicks)".into(), example: "zzz insights engagement --path /blog/post --format json".into() },
        CommandInfo { command: "zzz insights sources".into(), description: "Traffic sources ranked by engagement quality".into(), example: "zzz insights sources --range 30d --format json".into() },
        CommandInfo { command: "zzz insights conversions".into(), description: "Pages that lead to form submissions".into(), example: "zzz insights conversions --range 30d --format json".into() },
        CommandInfo { command: "zzz insights crawl-health".into(), description: "Crawler activity correlated with content performance".into(), example: "zzz insights crawl-health --range 30d --format json".into() },
        CommandInfo { command: "zzz realtime".into(), description: "Active users and pages in last 5 minutes".into(), example: "zzz realtime --format json".into() },
        CommandInfo { command: "zzz schema dimensions".into(), description: "List available query dimensions".into(), example: "zzz schema dimensions --format json".into() },
        CommandInfo { command: "zzz schema metrics".into(), description: "List available query metrics".into(), example: "zzz schema metrics --format json".into() },
        CommandInfo { command: "zzz schema tables".into(), description: "Describe database tables and columns".into(), example: "zzz schema tables --format json".into() },
        CommandInfo { command: "zzz ingest".into(), description: "Ingest web server logs (nginx/Caddy/Apache). Optional.".into(), example: "zzz ingest /var/log/nginx/access.log --site-id example.com".into() },
    ]
}

fn col(name: &str, dtype: &str, desc: &str) -> ColumnInfo {
    ColumnInfo {
        name: name.to_string(),
        data_type: dtype.to_string(),
        description: desc.to_string(),
    }
}
