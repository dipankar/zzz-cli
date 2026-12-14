use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use duckdb::{Connection, params};
use uuid::Uuid;

use crate::error::{Result, ZzzError};
use crate::models::analytics::*;

/// Repository for analytics operations
pub struct AnalyticsRepository {
    conn: Arc<Mutex<Connection>>,
}

impl AnalyticsRepository {
    pub fn new(conn: Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    /// Record a request log
    pub fn record_request(&self, log: &RequestLog) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            r#"
            INSERT INTO request_logs (
                id, site_id, timestamp, method, path, query_string, ip_hash, user_agent,
                browser, browser_version, os, os_version, device_type, is_bot,
                referrer, referrer_domain, utm_source, utm_medium, utm_campaign, utm_term, utm_content,
                country_code, city, status_code, response_time_ms, response_size_bytes
            ) VALUES (
                ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?
            )
            "#,
            params![
                log.id.to_string(),
                log.site_id,
                log.timestamp.to_rfc3339(),
                log.method,
                log.path,
                log.query_string,
                log.ip_hash,
                log.user_agent,
                log.browser,
                log.browser_version,
                log.os,
                log.os_version,
                log.device_type.to_string(),
                log.is_bot,
                log.referrer,
                log.referrer_domain,
                log.utm_source,
                log.utm_medium,
                log.utm_campaign,
                log.utm_term,
                log.utm_content,
                log.country_code,
                log.city,
                log.status_code as i16,
                log.response_time_ms as i32,
                log.response_size_bytes as i64,
            ],
        )?;
        Ok(())
    }

    /// Record an engagement event
    pub fn record_event(&self, event: &EngagementEvent) -> Result<()> {
        let conn = self.lock_conn()?;
        let event_data_json = serde_json::to_string(&event.event_data)?;
        conn.execute(
            r#"
            INSERT INTO engagement_events (id, site_id, session_id, page_path, event_type, event_data, timestamp)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#,
            params![
                event.id.to_string(),
                event.site_id,
                event.session_id,
                event.page_path,
                event.event_type.to_string(),
                event_data_json,
                event.timestamp.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    /// Record a form submission
    pub fn record_form(&self, submission: &FormSubmission) -> Result<()> {
        let conn = self.lock_conn()?;
        let form_data_json = serde_json::to_string(&submission.form_data)?;
        conn.execute(
            r#"
            INSERT INTO form_submissions (
                id, site_id, form_id, session_id, page_path, form_data, ip_hash, timestamp
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            params![
                submission.id.to_string(),
                submission.site_id,
                submission.form_id,
                submission.session_id,
                submission.page_path,
                form_data_json,
                submission.ip_hash,
                submission.timestamp.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    /// Get analytics overview for a site
    pub fn overview(
        &self,
        site_id: Option<&str>,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<AnalyticsOverview> {
        let conn = self.lock_conn()?;

        let site_filter = site_id
            .map(|s| format!("AND site_id = '{}'", s.replace('\'', "''")))
            .unwrap_or_default();

        // Total pageviews and unique visitors
        let sql = format!(
            r#"
            SELECT COUNT(*) as total, COUNT(DISTINCT ip_hash) as uniq
            FROM request_logs
            WHERE timestamp BETWEEN ? AND ?
              AND status_code = 200 AND is_bot = false {}
            "#,
            site_filter
        );
        let (total_pageviews, unique_visitors): (i64, i64) = conn
            .query_row(&sql, params![from.to_rfc3339(), to.to_rfc3339()], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap_or((0, 0));

        // Top pages
        let sql = format!(
            r#"
            SELECT path, COUNT(*) as views, COUNT(DISTINCT ip_hash) as uniq
            FROM request_logs
            WHERE timestamp BETWEEN ? AND ?
              AND status_code = 200 AND is_bot = false {}
            GROUP BY path ORDER BY views DESC LIMIT 10
            "#,
            site_filter
        );
        let mut stmt = conn.prepare(&sql)?;
        let top_pages: Vec<PageViewCount> = stmt
            .query_map(params![from.to_rfc3339(), to.to_rfc3339()], |row| {
                Ok(PageViewCount {
                    path: row.get(0)?,
                    views: row.get::<_, i64>(1)? as u64,
                    unique: row.get::<_, i64>(2)? as u64,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        // Top referrers
        let sql = format!(
            r#"
            SELECT referrer_domain, COUNT(*) as count
            FROM request_logs
            WHERE timestamp BETWEEN ? AND ?
              AND referrer_domain IS NOT NULL AND is_bot = false {}
            GROUP BY referrer_domain ORDER BY count DESC LIMIT 10
            "#,
            site_filter
        );
        let mut stmt = conn.prepare(&sql)?;
        let top_referrers: Vec<ReferrerCount> = stmt
            .query_map(params![from.to_rfc3339(), to.to_rfc3339()], |row| {
                Ok(ReferrerCount {
                    domain: row.get(0)?,
                    count: row.get::<_, i64>(1)? as u64,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        // Device breakdown
        let sql = format!(
            r#"
            SELECT device_type, COUNT(*) as count
            FROM request_logs
            WHERE timestamp BETWEEN ? AND ? AND is_bot = false {}
            GROUP BY device_type
            "#,
            site_filter
        );
        let mut stmt = conn.prepare(&sql)?;
        let mut device_breakdown = DeviceBreakdown::default();
        let results = stmt.query_map(params![from.to_rfc3339(), to.to_rfc3339()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        for result in results {
            if let Ok((device, count)) = result {
                match device.as_str() {
                    "desktop" => device_breakdown.desktop = count as u64,
                    "mobile" => device_breakdown.mobile = count as u64,
                    "tablet" => device_breakdown.tablet = count as u64,
                    "bot" => device_breakdown.bot = count as u64,
                    _ => {}
                }
            }
        }

        // Traffic by day
        let sql = format!(
            r#"
            SELECT DATE_TRUNC('day', timestamp) as date,
                   COUNT(*) as views,
                   COUNT(DISTINCT ip_hash) as uniq
            FROM request_logs
            WHERE timestamp BETWEEN ? AND ? AND is_bot = false {}
            GROUP BY date ORDER BY date
            "#,
            site_filter
        );
        let mut stmt = conn.prepare(&sql)?;
        let traffic_by_day: Vec<DailyTraffic> = stmt
            .query_map(params![from.to_rfc3339(), to.to_rfc3339()], |row| {
                Ok(DailyTraffic {
                    date: row.get::<_, String>(0)?,
                    views: row.get::<_, i64>(1)? as u64,
                    unique: row.get::<_, i64>(2)? as u64,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(AnalyticsOverview {
            period: format!("{} to {}", from.format("%Y-%m-%d"), to.format("%Y-%m-%d")),
            total_pageviews: total_pageviews as u64,
            unique_visitors: unique_visitors as u64,
            avg_session_duration: 0.0,
            bounce_rate: 0.0,
            top_pages,
            top_referrers,
            traffic_by_day,
            device_breakdown,
        })
    }

    /// List all form IDs with submission counts
    pub fn list_forms(&self, site_id: Option<&str>) -> Result<Vec<(String, u64)>> {
        let conn = self.lock_conn()?;
        let site_filter = site_id
            .map(|s| format!("WHERE site_id = '{}'", s.replace('\'', "''")))
            .unwrap_or_default();

        let sql = format!(
            "SELECT form_id, COUNT(*) as count FROM form_submissions {} GROUP BY form_id ORDER BY count DESC",
            site_filter
        );
        let mut stmt = conn.prepare(&sql)?;
        let results = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as u64))
            })?
            .filter_map(|r| r.ok())
            .collect();
        Ok(results)
    }

    /// Get form submissions for a form ID
    pub fn get_form_submissions(
        &self,
        form_id: &str,
        site_id: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<FormSubmission>> {
        let conn = self.lock_conn()?;
        let site_filter = site_id
            .map(|s| format!("AND site_id = '{}'", s.replace('\'', "''")))
            .unwrap_or_default();

        let sql = format!(
            r#"
            SELECT id, site_id, form_id, session_id, page_path, form_data, ip_hash, timestamp
            FROM form_submissions
            WHERE form_id = ? {}
            ORDER BY timestamp DESC LIMIT ? OFFSET ?
            "#,
            site_filter
        );
        let mut stmt = conn.prepare(&sql)?;
        let results = stmt
            .query_map(params![form_id, limit as i64, offset as i64], |row| {
                let id_str: String = row.get(0)?;
                let form_data_json: String = row.get(5)?;
                let timestamp_str: String = row.get(7)?;
                Ok(FormSubmission {
                    id: uuid::Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::new_v4()),
                    site_id: row.get(1)?,
                    form_id: row.get(2)?,
                    session_id: row.get(3)?,
                    page_path: row.get(4)?,
                    form_data: serde_json::from_str(&form_data_json)
                        .unwrap_or(serde_json::Value::Null),
                    ip_hash: row.get(6)?,
                    timestamp: DateTime::parse_from_rfc3339(&timestamp_str)
                        .map(|d| d.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        Ok(results)
    }

    /// Execute a custom SQL query (read-only)
    pub fn query(&self, sql: &str, limit: usize) -> Result<Vec<serde_json::Value>> {
        let sql_upper = sql.to_uppercase();
        if sql_upper.contains("INSERT")
            || sql_upper.contains("UPDATE")
            || sql_upper.contains("DELETE")
            || sql_upper.contains("DROP")
            || sql_upper.contains("CREATE")
            || sql_upper.contains("ALTER")
        {
            return Err(ZzzError::Query(
                "Only SELECT queries are allowed".to_string(),
            ));
        }

        let conn = self.lock_conn()?;
        let limited_sql = if sql_upper.contains("LIMIT") {
            sql.to_string()
        } else {
            format!("{} LIMIT {}", sql, limit)
        };

        let mut stmt = conn.prepare(&limited_sql)?;
        let column_count = stmt.column_count();
        let column_names: Vec<String> = (0..column_count)
            .map(|i| {
                stmt.column_name(i)
                    .map(|s| s.to_string())
                    .unwrap_or_default()
            })
            .collect();

        let mut rows = stmt.query([])?;
        let mut results = Vec::new();

        while let Some(row) = rows.next()? {
            let mut obj = serde_json::Map::new();
            for (i, name) in column_names.iter().enumerate() {
                if let Ok(v) = row.get::<_, i64>(i) {
                    obj.insert(name.clone(), serde_json::Value::Number(v.into()));
                } else if let Ok(v) = row.get::<_, f64>(i) {
                    if let Some(n) = serde_json::Number::from_f64(v) {
                        obj.insert(name.clone(), serde_json::Value::Number(n));
                    }
                } else if let Ok(v) = row.get::<_, String>(i) {
                    obj.insert(name.clone(), serde_json::Value::String(v));
                } else if let Ok(v) = row.get::<_, bool>(i) {
                    obj.insert(name.clone(), serde_json::Value::Bool(v));
                } else {
                    obj.insert(name.clone(), serde_json::Value::Null);
                }
            }
            results.push(serde_json::Value::Object(obj));
        }

        Ok(results)
    }

    fn lock_conn(&self) -> Result<std::sync::MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|e| ZzzError::Database(duckdb::Error::InvalidParameterName(e.to_string())))
    }
}
