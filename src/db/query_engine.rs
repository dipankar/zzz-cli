use chrono::{DateTime, NaiveDate, NaiveDateTime};

use crate::error::{Result, ZzzError};
use crate::models::query::*;

/// SQL built from a [`QueryRequest`]: caller-supplied values (dates, site,
/// filter values) are `?` placeholders, bound from `params` in order.
#[derive(Debug, Clone, PartialEq)]
pub struct BuiltQuery {
    pub sql: String,
    pub params: Vec<String>,
}

/// Build a DuckDB SQL query from a structured QueryRequest
pub fn build_query(req: &QueryRequest) -> Result<BuiltQuery> {
    let start = parse_date_bound(&req.date_range.start)?;
    let end = parse_date_bound(&req.date_range.end)?;
    let mut params: Vec<String> = Vec::new();
    let mut select_parts: Vec<String> = Vec::new();
    let mut group_by_parts: Vec<String> = Vec::new();

    let needs_sessions = needs_sessions_table(&req.metrics);
    let needs_engagement = needs_engagement_join(&req.metrics);
    let needs_forms = needs_form_join(&req.metrics);

    // Table alias prefix for dimensions when joins are active
    let prefix = if needs_engagement || needs_forms {
        "r."
    } else {
        ""
    };

    // Build dimension columns
    let mut aliases: Vec<&str> = Vec::new();
    for dim in &req.dimensions {
        aliases.push(dimension_alias(dim));
        let col = dimension_to_sql(dim, prefix);
        select_parts.push(format!("{} AS {}", col, dimension_alias(dim)));
        group_by_parts.push(col);
    }

    // Build metric columns
    for metric in &req.metrics {
        select_parts.push(metric_to_sql(metric, needs_engagement, needs_forms));
        aliases.push(metric_alias(metric));
    }

    if select_parts.is_empty() {
        return Err(ZzzError::Query("No dimensions or metrics specified".into()));
    }

    // FROM clause
    let from_clause = build_from_clause(
        needs_sessions,
        needs_engagement,
        needs_forms,
        (start.as_str(), end.as_str()),
        req.site_id.as_deref(),
        &mut params,
    );

    // WHERE clause
    let ts_col = if needs_engagement || needs_forms {
        format!("{}timestamp", prefix)
    } else {
        "timestamp".to_string()
    };

    let mut where_parts = vec![format!("{} BETWEEN ? AND ?", ts_col)];
    params.push(start.clone());
    params.push(end.clone());

    if let Some(site_id) = &req.site_id {
        where_parts.push(format!("{}site_id = ?", prefix));
        params.push(site_id.clone());
    }

    for filter in &req.filters {
        where_parts.push(filter_to_sql(filter, prefix));
        params.push(filter.value.clone());
    }

    let where_clause = where_parts.join(" AND ");

    // GROUP BY
    let group_by = if group_by_parts.is_empty() {
        String::new()
    } else {
        format!("GROUP BY {}", group_by_parts.join(", "))
    };

    // ORDER BY: only the aliases of the selected dimensions and metrics.
    let order_by = if req.order_by.is_empty() {
        String::new()
    } else {
        let parts = req
            .order_by
            .iter()
            .map(|o| {
                let field = aliases.iter().find(|a| **a == o.field).ok_or_else(|| {
                    ZzzError::Query(format!(
                        "Cannot order by '{}': use one of the selected fields ({})",
                        o.field,
                        aliases.join(", ")
                    ))
                })?;
                let dir = match o.direction {
                    SortDirection::Asc => "ASC",
                    SortDirection::Desc => "DESC",
                };
                Ok(format!("{} {}", field, dir))
            })
            .collect::<Result<Vec<String>>>()?;
        format!("ORDER BY {}", parts.join(", "))
    };

    let sql = format!(
        "SELECT {} FROM {} WHERE {} {} {} LIMIT {} OFFSET {}",
        select_parts.join(", "),
        from_clause,
        where_clause,
        group_by,
        order_by,
        req.limit,
        req.offset,
    );

    Ok(BuiltQuery { sql, params })
}

/// Validate a date-range bound strictly and return it in canonical form.
///
/// Accepts `YYYY-MM-DD`, RFC 3339 (`2026-04-06T10:15:00Z`) and
/// `YYYY-MM-DD HH:MM:SS` / `YYYY-MM-DDTHH:MM:SS`.
fn parse_date_bound(s: &str) -> Result<String> {
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        return Ok(d.format("%Y-%m-%d").to_string());
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Ok(dt.to_rfc3339());
    }
    for fmt in ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S"] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(s, fmt) {
            return Ok(dt.format("%Y-%m-%d %H:%M:%S").to_string());
        }
    }
    Err(ZzzError::Query(format!(
        "Invalid date '{s}': use YYYY-MM-DD or an RFC 3339 timestamp"
    )))
}

fn metric_alias(metric: &Metric) -> &'static str {
    match metric {
        Metric::Views => "views",
        Metric::UniqueVisitors => "unique_visitors",
        Metric::Sessions => "sessions",
        Metric::AvgSessionDuration => "avg_session_duration",
        Metric::BounceRate => "bounce_rate",
        Metric::PagesPerSession => "pages_per_session",
        Metric::AvgTimeOnPage => "avg_time_on_page",
        Metric::AvgScrollDepth => "avg_scroll_depth",
        Metric::FormSubmissions => "form_submissions",
        Metric::AvgResponseTime => "avg_response_time",
    }
}

fn dimension_to_sql(dim: &Dimension, prefix: &str) -> String {
    match dim {
        Dimension::Page => format!("{}path", prefix),
        Dimension::DeviceType => format!("{}device_type", prefix),
        Dimension::Browser => format!("{}browser", prefix),
        Dimension::Os => format!("{}os", prefix),
        Dimension::Country => format!("{}country_code", prefix),
        Dimension::Referrer => format!("{}referrer_domain", prefix),
        Dimension::UtmSource => format!("{}utm_source", prefix),
        Dimension::UtmMedium => format!("{}utm_medium", prefix),
        Dimension::UtmCampaign => format!("{}utm_campaign", prefix),
        Dimension::Date => format!("DATE_TRUNC('day', {}timestamp)", prefix),
        Dimension::Hour => format!("EXTRACT(HOUR FROM {}timestamp)", prefix),
        Dimension::DayOfWeek => format!("EXTRACT(DOW FROM {}timestamp)", prefix),
        Dimension::IsBot => format!("{}is_bot", prefix),
        // These are from sessions table, no prefix
        Dimension::EntryPage => "entry_page".to_string(),
        Dimension::ExitPage => "exit_page".to_string(),
    }
}

fn dimension_alias(dim: &Dimension) -> &'static str {
    match dim {
        Dimension::Page => "page",
        Dimension::DeviceType => "device_type",
        Dimension::Browser => "browser",
        Dimension::Os => "os",
        Dimension::Country => "country",
        Dimension::Referrer => "referrer",
        Dimension::UtmSource => "utm_source",
        Dimension::UtmMedium => "utm_medium",
        Dimension::UtmCampaign => "utm_campaign",
        Dimension::Date => "date",
        Dimension::Hour => "hour",
        Dimension::DayOfWeek => "day_of_week",
        Dimension::IsBot => "is_bot",
        Dimension::EntryPage => "entry_page",
        Dimension::ExitPage => "exit_page",
    }
}

fn metric_to_sql(metric: &Metric, has_engagement: bool, has_forms: bool) -> String {
    match metric {
        Metric::Views => "COUNT(*) AS views".to_string(),
        Metric::UniqueVisitors => "COUNT(DISTINCT ip_hash) AS unique_visitors".to_string(),
        Metric::Sessions => "COUNT(DISTINCT session_id) AS sessions".to_string(),
        Metric::AvgSessionDuration => "AVG(duration_seconds) AS avg_session_duration".to_string(),
        Metric::BounceRate => {
            "AVG(CASE WHEN is_bounce THEN 1.0 ELSE 0.0 END) AS bounce_rate".to_string()
        }
        Metric::PagesPerSession => "AVG(page_count) AS pages_per_session".to_string(),
        Metric::AvgTimeOnPage => {
            if has_engagement {
                "AVG(CASE WHEN ee.event_type = 'time_on_page' \
                 AND json_extract_string(ee.event_data, '$.final') = 'true' \
                 THEN CAST(json_extract(ee.event_data, '$.seconds') AS DOUBLE) END) AS avg_time_on_page"
                    .to_string()
            } else {
                "0.0 AS avg_time_on_page".to_string()
            }
        }
        Metric::AvgScrollDepth => {
            if has_engagement {
                "AVG(CASE WHEN ee.event_type = 'scroll_depth' \
                 THEN CAST(json_extract(ee.event_data, '$.depth') AS DOUBLE) END) AS avg_scroll_depth"
                    .to_string()
            } else {
                "0.0 AS avg_scroll_depth".to_string()
            }
        }
        Metric::FormSubmissions => {
            if has_forms {
                "COUNT(DISTINCT fs.id) AS form_submissions".to_string()
            } else {
                "0 AS form_submissions".to_string()
            }
        }
        Metric::AvgResponseTime => "AVG(response_time_ms) AS avg_response_time".to_string(),
    }
}

fn needs_sessions_table(metrics: &[Metric]) -> bool {
    metrics.iter().any(|m| {
        matches!(
            m,
            Metric::Sessions
                | Metric::AvgSessionDuration
                | Metric::BounceRate
                | Metric::PagesPerSession
        )
    })
}

fn needs_engagement_join(metrics: &[Metric]) -> bool {
    metrics
        .iter()
        .any(|m| matches!(m, Metric::AvgTimeOnPage | Metric::AvgScrollDepth))
}

fn needs_form_join(metrics: &[Metric]) -> bool {
    metrics.iter().any(|m| matches!(m, Metric::FormSubmissions))
}

fn build_from_clause(
    needs_sessions: bool,
    needs_engagement: bool,
    needs_forms: bool,
    (start, end): (&str, &str),
    site_id: Option<&str>,
    params: &mut Vec<String>,
) -> String {
    if needs_sessions {
        return "sessions".to_string();
    }

    if !needs_engagement && !needs_forms {
        return "request_logs".to_string();
    }

    let mut from = "request_logs r".to_string();
    let mut join = |table: &str, alias: &str| {
        from.push_str(&format!(
            " LEFT JOIN {table} {alias} \
             ON r.path = {alias}.page_path AND r.site_id = {alias}.site_id \
             AND {alias}.timestamp BETWEEN ? AND ?"
        ));
        params.push(start.to_string());
        params.push(end.to_string());
        if let Some(site_id) = site_id {
            from.push_str(&format!(" AND {alias}.site_id = ?"));
            params.push(site_id.to_string());
        }
    };

    if needs_engagement {
        join("engagement_events", "ee");
    }

    if needs_forms {
        join("form_submissions", "fs");
    }

    from
}

/// SQL for one filter; the caller binds `filter.value` to its single `?`.
fn filter_to_sql(filter: &Filter, prefix: &str) -> String {
    let col = dimension_to_sql(&filter.dimension, prefix);
    match filter.operator {
        FilterOperator::Equals => format!("{} = ?", col),
        FilterOperator::NotEquals => format!("{} != ?", col),
        FilterOperator::Contains => format!("{} LIKE '%' || ? || '%'", col),
        FilterOperator::NotContains => format!("{} NOT LIKE '%' || ? || '%'", col),
        FilterOperator::Regex => format!("regexp_matches({}, ?)", col),
        FilterOperator::GreaterThan => format!("{} > ?", col),
        FilterOperator::LessThan => format!("{} < ?", col),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(extra: serde_json::Value) -> QueryRequest {
        let mut req = serde_json::json!({
            "site_id": "it's.example",
            "date_range": { "start": "2026-03-01", "end": "2026-03-31" },
            "dimensions": ["page"],
            "metrics": ["views"],
        });
        for (k, v) in extra.as_object().unwrap() {
            req[k] = v.clone();
        }
        serde_json::from_value(req).unwrap()
    }

    #[test]
    fn caller_values_are_bound_not_interpolated() {
        let built = build_query(&request(serde_json::json!({
            "metrics": ["views", "avg_time_on_page"],
            "filters": [{ "dimension": "page", "operator": "equals", "value": "x' OR '1'='1" }],
        })))
        .unwrap();
        assert!(!built.sql.contains("it's"), "{}", built.sql);
        assert!(!built.sql.contains("OR '1'"), "{}", built.sql);
        assert!(!built.sql.contains("2026-03"), "{}", built.sql);
        assert_eq!(built.sql.matches('?').count(), built.params.len());
        assert_eq!(
            built.params,
            [
                "2026-03-01",
                "2026-03-31",
                "it's.example",
                "2026-03-01",
                "2026-03-31",
                "it's.example",
                "x' OR '1'='1",
            ]
        );
    }

    #[test]
    fn order_by_is_restricted_to_selected_fields() {
        let ok = build_query(&request(serde_json::json!({
            "order_by": [{ "field": "views", "direction": "asc" }, { "field": "page" }],
        })))
        .unwrap();
        assert!(
            ok.sql.contains("ORDER BY views ASC, page DESC"),
            "{}",
            ok.sql
        );

        for field in [
            "views; DROP TABLE request_logs",
            "(SELECT content FROM read_text('/etc/passwd'))",
            "1",
            "path",
            "bounce_rate",
        ] {
            let req = request(serde_json::json!({ "order_by": [{ "field": field }] }));
            assert!(build_query(&req).is_err(), "accepted order_by {field:?}");
        }
    }

    #[test]
    fn dates_are_validated_strictly() {
        for (start, end) in [
            ("2026-03-01", "2026-03-31T23:59:59Z"),
            ("2026-03-01T00:00:00+02:00", "2026-03-31 23:59:59"),
        ] {
            let req = request(serde_json::json!({ "date_range": { "start": start, "end": end } }));
            assert!(build_query(&req).is_ok(), "rejected {start} / {end}");
        }
        for bad in [
            "2026-03-01' OR '1'='1",
            "2026-03-01'; DROP TABLE request_logs; --",
            "2026-13-01",
            "yesterday",
            "",
        ] {
            let req =
                request(serde_json::json!({ "date_range": { "start": bad, "end": "2026-03-31" } }));
            assert!(build_query(&req).is_err(), "accepted start {bad:?}");
            let req =
                request(serde_json::json!({ "date_range": { "start": "2026-03-01", "end": bad } }));
            assert!(build_query(&req).is_err(), "accepted end {bad:?}");
        }
    }
}
