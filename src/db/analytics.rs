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
        for (device, count) in results.flatten() {
            match device.as_str() {
                "desktop" => device_breakdown.desktop = count as u64,
                "mobile" => device_breakdown.mobile = count as u64,
                "tablet" => device_breakdown.tablet = count as u64,
                "bot" => device_breakdown.bot = count as u64,
                _ => {}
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

    /// Execute a read-only SQL query and return the rows as JSON objects.
    ///
    /// The SQL is run as a subquery, `SELECT * FROM (<sql>) LIMIT <limit>`,
    /// so it must be a single query expression (`SELECT`, `WITH`, `VALUES`).
    /// Statements such as `INSERT`, `DROP`, `COPY`, `ATTACH`, `INSTALL`,
    /// `LOAD`, `SET` or `PRAGMA` do not parse there. Before anything runs,
    /// DuckDB's own parser must see exactly one `SELECT` statement
    /// (`Connection::prepare` would otherwise execute every statement but the
    /// last). File access from inside a query (`read_text`, `read_csv`, ...)
    /// is blocked by the database's locked configuration
    /// (`db::connection::lock_down`).
    pub fn query(&self, sql: &str, limit: usize) -> Result<Vec<serde_json::Value>> {
        self.query_with_params(sql, &[], limit)
    }

    /// Like [`AnalyticsRepository::query`], with `?` placeholders bound to
    /// `params` in order.
    pub fn query_with_params(
        &self,
        sql: &str,
        params: &[String],
        limit: usize,
    ) -> Result<Vec<serde_json::Value>> {
        let body = sql.trim_end_matches(|c: char| c == ';' || c.is_whitespace());
        if body.trim().is_empty() {
            return Err(ZzzError::Query("Empty query".to_string()));
        }
        // Newlines keep a trailing `--` comment from swallowing the wrapper.
        let wrapped = format!("SELECT * FROM (\n{body}\n) AS zzz_query LIMIT {limit}");

        let conn = self.lock_conn()?;
        ensure_single_select(&conn, &wrapped)?;
        let mut stmt = conn.prepare(&wrapped).map_err(|e| {
            ZzzError::Query(format!("Only a single read-only query is allowed: {e}"))
        })?;
        let mut rows = stmt.query(duckdb::params_from_iter(params.iter()))?;
        // Column names are only known once the statement has run.
        let column_names: Vec<String> = rows.as_ref().map(|s| s.column_names()).unwrap_or_default();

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

/// Reject `sql` unless DuckDB parses it as exactly one `SELECT` statement.
///
/// `json_serialize_sql` runs DuckDB's parser without executing anything (the
/// SQL is a bound value here) and only serializes `SELECT` statements.
fn ensure_single_select(conn: &Connection, sql: &str) -> Result<()> {
    let parsed: String = conn.query_row("SELECT json_serialize_sql(?::VARCHAR)", [sql], |row| {
        row.get(0)
    })?;
    let parsed: serde_json::Value = serde_json::from_str(&parsed)?;
    let statements = parsed["statements"].as_array().map_or(0, Vec::len);
    if parsed["error"].as_bool() != Some(false) || statements != 1 {
        let reason = parsed["error_message"]
            .as_str()
            .unwrap_or("more than one statement");
        return Err(ZzzError::Query(format!(
            "Only a single read-only query is allowed: {reason}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::db::connection::AnalyticsDb;
    use crate::db::query_engine::build_query;
    use crate::models::query::QueryRequest;

    /// A locked-down database with two page views on example.com.
    fn db() -> AnalyticsDb {
        let db = AnalyticsDb::in_memory().unwrap();
        db.connection()
            .lock()
            .unwrap()
            .execute_batch(
                "INSERT INTO request_logs (id, site_id, timestamp, path, ip_hash, is_bot, status_code)
                 VALUES (uuid(), 'example.com', TIMESTAMPTZ '2026-03-01 10:00:00+00', '/', 'h1', false, 200),
                        (uuid(), 'example.com', TIMESTAMPTZ '2026-03-02 10:00:00+00', '/a', 'h2', false, 200);",
            )
            .unwrap();
        db
    }

    #[test]
    fn sql_endpoint_rejects_file_extension_and_write_access() {
        let db = db();
        let repo = db.repository();
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("x.csv");
        let other = dir.path().join("other.duckdb");
        let attempts = [
            "SELECT * FROM read_text('/etc/passwd')".to_string(),
            "SELECT * FROM read_csv('/etc/passwd')".to_string(),
            "SELECT * FROM glob('/etc/*')".to_string(),
            "COPY (SELECT 1) TO '/tmp/x'".to_string(),
            format!("COPY (SELECT 1) TO '{}'", out.display()),
            format!("SELECT 1; COPY (SELECT 1) TO '{}'", out.display()),
            format!(
                "SELECT 1) t; COPY (SELECT 1) TO '{}'; SELECT * FROM (SELECT 1",
                out.display()
            ),
            format!("ATTACH '{}' AS other", other.display()),
            "SELECT 1) t; DELETE FROM request_logs; SELECT * FROM (SELECT 1".to_string(),
            "SELECT 1) t; DROP TABLE request_logs; SELECT * FROM (SELECT 1".to_string(),
            "SELECT 1) t; SET threads = 1; SELECT * FROM (SELECT 1".to_string(),
            "INSTALL httpfs".to_string(),
            "LOAD httpfs".to_string(),
            "SET enable_external_access = true".to_string(),
            "SET lock_configuration = false".to_string(),
            "PRAGMA enable_external_access".to_string(),
            "DELETE FROM request_logs".to_string(),
            "DROP TABLE request_logs".to_string(),
            "TRUNCATE request_logs".to_string(),
            "  ;  ".to_string(),
        ];
        for sql in &attempts {
            assert!(repo.query(sql, 10).is_err(), "accepted: {sql}");
        }
        assert!(!out.exists());
        assert!(!other.exists());
        let rows = repo
            .query("SELECT COUNT(*) AS n FROM request_logs", 10)
            .unwrap();
        assert_eq!(rows[0]["n"], 2);
    }

    /// The lock holds at the engine level too, not just in `query()`.
    #[test]
    fn connection_configuration_is_locked() {
        let db = db();
        let conn = db.connection();
        let conn = conn.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("x.parquet");
        for sql in [
            "SELECT * FROM read_text('/etc/passwd')".to_string(),
            format!("COPY (SELECT 1) TO '{}'", out.display()),
            format!(
                "ATTACH '{}' AS other",
                dir.path().join("o.duckdb").display()
            ),
            "INSTALL httpfs".to_string(),
            format!(
                "LOAD '{}'",
                dir.path().join("evil.duckdb_extension").display()
            ),
            "SET enable_external_access = true".to_string(),
            "SET autoload_known_extensions = true".to_string(),
            "SET allowed_directories = ['/']".to_string(),
            "RESET lock_configuration".to_string(),
        ] {
            assert!(conn.execute_batch(&sql).is_err(), "accepted: {sql}");
        }
        assert!(!out.exists());
    }

    #[test]
    fn normal_queries_still_work() {
        let db = db();
        let repo = db.repository();

        let rows = repo
            .query(
                "SELECT path, COUNT(*) AS views FROM request_logs GROUP BY path ORDER BY path;",
                10,
            )
            .unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["path"], "/");
        assert_eq!(rows[0]["views"], 1);

        // The limit caps the result; trailing comments are fine; column
        // names that contain keywords (updated_at) are not rejected.
        let rows = repo
            .query("SELECT 1 AS updated_at FROM request_logs -- note", 1)
            .unwrap();
        assert_eq!(rows.len(), 1);
        let rows = repo
            .query(
                "WITH t AS (SELECT path FROM request_logs) SELECT * FROM t LIMIT 5",
                10,
            )
            .unwrap();
        assert_eq!(rows.len(), 2);

        let rows = repo
            .query_with_params(
                "SELECT COUNT(*) AS n FROM request_logs WHERE site_id = ?",
                &["example.com".to_string()],
                10,
            )
            .unwrap();
        assert_eq!(rows[0]["n"], 2);
    }

    #[test]
    fn structured_queries_run_with_bound_parameters() {
        let db = db();
        let req: QueryRequest = serde_json::from_value(serde_json::json!({
            "site_id": "example.com",
            "date_range": { "start": "2026-03-01", "end": "2026-03-31" },
            "dimensions": ["page"],
            "metrics": ["views", "unique_visitors"],
            "filters": [{ "dimension": "page", "operator": "contains", "value": "a" }],
            "order_by": [{ "field": "views", "direction": "desc" }],
        }))
        .unwrap();
        let built = build_query(&req).unwrap();
        let rows = db
            .repository()
            .query_with_params(&built.sql, &built.params, req.limit)
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["page"], "/a");
        assert_eq!(rows[0]["views"], 1);
    }
}
