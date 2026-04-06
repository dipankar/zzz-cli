use crate::error::{Result, ZzzError};
use crate::models::query::*;

/// Build a DuckDB SQL query from a structured QueryRequest
pub fn build_query(req: &QueryRequest) -> Result<String> {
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
    for dim in &req.dimensions {
        let col = dimension_to_sql(dim, prefix);
        select_parts.push(format!("{} AS {}", col, dimension_alias(dim)));
        group_by_parts.push(col);
    }

    // Build metric columns
    for metric in &req.metrics {
        select_parts.push(metric_to_sql(metric, needs_engagement, needs_forms));
    }

    if select_parts.is_empty() {
        return Err(ZzzError::Query("No dimensions or metrics specified".into()));
    }

    // FROM clause
    let from_clause = build_from_clause(
        needs_sessions,
        needs_engagement,
        needs_forms,
        &req.date_range,
        req.site_id.as_deref(),
    );

    // WHERE clause
    let ts_col = if needs_engagement || needs_forms {
        format!("{}timestamp", prefix)
    } else {
        "timestamp".to_string()
    };

    let mut where_parts = vec![format!(
        "{} BETWEEN '{}' AND '{}'",
        ts_col, req.date_range.start, req.date_range.end
    )];

    if let Some(site_id) = &req.site_id {
        let site_col = format!("{}site_id", prefix);
        where_parts.push(format!("{} = '{}'", site_col, site_id.replace('\'', "''")));
    }

    for filter in &req.filters {
        where_parts.push(filter_to_sql(filter, prefix));
    }

    let where_clause = where_parts.join(" AND ");

    // GROUP BY
    let group_by = if group_by_parts.is_empty() {
        String::new()
    } else {
        format!("GROUP BY {}", group_by_parts.join(", "))
    };

    // ORDER BY
    let order_by = if req.order_by.is_empty() {
        String::new()
    } else {
        let parts: Vec<String> = req
            .order_by
            .iter()
            .map(|o| {
                let dir = match o.direction {
                    SortDirection::Asc => "ASC",
                    SortDirection::Desc => "DESC",
                };
                format!("{} {}", o.field, dir)
            })
            .collect();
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

    Ok(sql)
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
    date_range: &DateRange,
    site_id: Option<&str>,
) -> String {
    if needs_sessions {
        return "sessions".to_string();
    }

    if !needs_engagement && !needs_forms {
        return "request_logs".to_string();
    }

    let site_filter = site_id
        .map(|s| format!(" AND ee.site_id = '{}'", s.replace('\'', "''")))
        .unwrap_or_default();

    let site_filter_fs = site_id
        .map(|s| format!(" AND fs.site_id = '{}'", s.replace('\'', "''")))
        .unwrap_or_default();

    let mut from = "request_logs r".to_string();

    if needs_engagement {
        from.push_str(&format!(
            " LEFT JOIN engagement_events ee \
             ON r.path = ee.page_path AND r.site_id = ee.site_id \
             AND ee.timestamp BETWEEN '{}' AND '{}'{}",
            date_range.start, date_range.end, site_filter
        ));
    }

    if needs_forms {
        from.push_str(&format!(
            " LEFT JOIN form_submissions fs \
             ON r.path = fs.page_path AND r.site_id = fs.site_id \
             AND fs.timestamp BETWEEN '{}' AND '{}'{}",
            date_range.start, date_range.end, site_filter_fs
        ));
    }

    from
}

fn filter_to_sql(filter: &Filter, prefix: &str) -> String {
    let col = dimension_to_sql(&filter.dimension, prefix);
    let val = filter.value.replace('\'', "''");
    match filter.operator {
        FilterOperator::Equals => format!("{} = '{}'", col, val),
        FilterOperator::NotEquals => format!("{} != '{}'", col, val),
        FilterOperator::Contains => format!("{} LIKE '%{}%'", col, val),
        FilterOperator::NotContains => format!("{} NOT LIKE '%{}%'", col, val),
        FilterOperator::Regex => format!("regexp_matches({}, '{}')", col, val),
        FilterOperator::GreaterThan => format!("{} > '{}'", col, val),
        FilterOperator::LessThan => format!("{} < '{}'", col, val),
    }
}
