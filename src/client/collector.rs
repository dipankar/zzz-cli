use anyhow::Result;

use crate::models::site::SiteConfig;

/// HTTP client for remote zzz collector instances
pub struct CollectorClient {
    client: reqwest::Client,
    base_url: String,
    api_key: String,
}

impl CollectorClient {
    pub fn new(site: &SiteConfig) -> Self {
        Self {
            client: reqwest::Client::builder()
                .connect_timeout(std::time::Duration::from_secs(10))
                .timeout(std::time::Duration::from_secs(60))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
            base_url: site.collector_url.trim_end_matches('/').to_string(),
            api_key: site.api_key.clone(),
        }
    }

    /// Health check
    pub async fn health(&self) -> Result<serde_json::Value> {
        let resp = self
            .client
            .get(format!("{}/api/v1/health", self.base_url))
            .bearer_auth(&self.api_key)
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }

    /// Get analytics overview
    pub async fn overview(&self, range: &str, site_id: Option<&str>) -> Result<serde_json::Value> {
        let mut url = format!(
            "{}/api/v1/analytics/overview?range={}",
            self.base_url, range
        );
        if let Some(sid) = site_id {
            url.push_str(&format!("&site_id={}", sid));
        }
        let resp = self
            .client
            .get(&url)
            .bearer_auth(&self.api_key)
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }

    /// Execute structured query
    pub async fn query(&self, request: &serde_json::Value) -> Result<serde_json::Value> {
        let resp = self
            .client
            .post(format!("{}/api/v1/analytics/query", self.base_url))
            .bearer_auth(&self.api_key)
            .json(request)
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }

    /// Execute raw SQL
    pub async fn sql(&self, sql: &str, limit: usize) -> Result<serde_json::Value> {
        let resp = self
            .client
            .post(format!("{}/api/v1/analytics/sql", self.base_url))
            .bearer_auth(&self.api_key)
            .json(&serde_json::json!({ "sql": sql, "limit": limit }))
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }

    /// Get real-time analytics
    pub async fn realtime(&self) -> Result<serde_json::Value> {
        let resp = self
            .client
            .get(format!("{}/api/v1/analytics/realtime", self.base_url))
            .bearer_auth(&self.api_key)
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }

    /// List forms
    pub async fn list_forms(&self, site_id: Option<&str>) -> Result<serde_json::Value> {
        let mut url = format!("{}/api/v1/forms", self.base_url);
        if let Some(sid) = site_id {
            url.push_str(&format!("?site_id={}", sid));
        }
        let resp = self
            .client
            .get(&url)
            .bearer_auth(&self.api_key)
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }

    /// Get data lifecycle status
    pub async fn data_status(&self, site_id: Option<&str>) -> Result<serde_json::Value> {
        let mut url = format!("{}/api/v1/data/status", self.base_url);
        if let Some(sid) = site_id {
            url.push_str(&format!("?site_id={}", sid));
        }
        let resp = self
            .client
            .get(&url)
            .bearer_auth(&self.api_key)
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }

    /// Trigger compaction
    pub async fn compact(&self) -> Result<serde_json::Value> {
        let resp = self
            .client
            .post(format!("{}/api/v1/data/compact", self.base_url))
            .bearer_auth(&self.api_key)
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }

    /// Erase data (GDPR right to erasure)
    pub async fn erase(&self, request: &serde_json::Value) -> Result<serde_json::Value> {
        let resp = self
            .client
            .post(format!("{}/api/v1/data/erase", self.base_url))
            .bearer_auth(&self.api_key)
            .json(request)
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }
}
