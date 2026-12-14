use anyhow::Result;

use crate::config::cli_config_dir;
use crate::db::connection::AnalyticsDb;
use crate::db::query_engine;
use crate::models::query::QueryRequest;

/// Analytics client that queries a local DuckDB (synced from S3)
pub struct LocalAnalyticsClient {
    db: AnalyticsDb,
    site_id: String,
}

impl LocalAnalyticsClient {
    pub fn open(alias: &str, site_id: &str) -> Result<Self> {
        let db_path = cli_config_dir()
            .join("data")
            .join(alias)
            .join("analytics.duckdb");

        if !db_path.exists() {
            anyhow::bail!("No local data for site '{}'. Run `zzz sync` first.", alias);
        }

        // Locked down: `zzz analytics sql` must not reach other files.
        let db = AnalyticsDb::open_for_queries(&db_path)?;
        Ok(Self {
            db,
            site_id: site_id.to_string(),
        })
    }

    pub fn overview(&self, range: &str) -> Result<serde_json::Value> {
        let (from, to) = parse_range(range);
        let repo = self.db.repository();
        let overview = repo.overview(Some(&self.site_id), from, to)?;
        Ok(serde_json::to_value(overview)?)
    }

    pub fn query(&self, req: &serde_json::Value) -> Result<serde_json::Value> {
        let req: QueryRequest = serde_json::from_value(req.clone())?;
        let built = query_engine::build_query(&req)?;
        let repo = self.db.repository();
        let rows = repo.query_with_params(&built.sql, &built.params, req.limit)?;
        Ok(serde_json::json!({
            "rows": rows,
            "total_rows": rows.len(),
        }))
    }

    pub fn sql(&self, sql: &str, limit: usize) -> Result<serde_json::Value> {
        let repo = self.db.repository();
        let rows = repo.query(sql, limit)?;
        Ok(serde_json::to_value(rows)?)
    }
}

fn parse_range(range: &str) -> (chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>) {
    let to = chrono::Utc::now();
    let days = range
        .strip_suffix('d')
        .and_then(|n| n.parse::<i64>().ok())
        .unwrap_or(30);
    let from = to - chrono::Duration::days(days);
    (from, to)
}
