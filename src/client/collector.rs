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

    fn filtered_get(
        &self,
        path: &str,
        range: Option<&str>,
        site_id: Option<&str>,
    ) -> reqwest::RequestBuilder {
        let mut request = self
            .client
            .get(format!("{}/api/v1/{path}", self.base_url))
            .bearer_auth(&self.api_key);
        if let Some(range) = range {
            request = request.query(&[("range", range)]);
        }
        if let Some(site_id) = site_id {
            request = request.query(&[("site_id", site_id)]);
        }
        request
    }

    /// Get analytics overview
    pub async fn overview(&self, range: &str, site_id: Option<&str>) -> Result<serde_json::Value> {
        let resp = self
            .filtered_get("analytics/overview", Some(range), site_id)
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
        let resp = self
            .filtered_get("forms", None, site_id)
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }

    /// Get data lifecycle status
    pub async fn data_status(&self, site_id: Option<&str>) -> Result<serde_json::Value> {
        let resp = self
            .filtered_get("data/status", None, site_id)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn request(path: &str, range: Option<&str>, site_id: Option<&str>) -> reqwest::Request {
        let client = CollectorClient {
            client: reqwest::Client::new(),
            base_url: "https://collector.example".into(),
            api_key: String::new(),
        };
        client.filtered_get(path, range, site_id).build().unwrap()
    }

    #[test]
    fn overview_encodes_both_filters() {
        let req = request("analytics/overview", Some("x&y #한+"), Some("a&b c+d"));
        assert_eq!(
            req.url().query(),
            Some("range=x%26y+%23%ED%95%9C%2B&site_id=a%26b+c%2Bd")
        );
    }

    #[test]
    fn ordinary_overview_filters_keep_their_order() {
        let req = request("analytics/overview", Some("30d"), Some("example.com"));
        assert_eq!(req.url().query(), Some("range=30d&site_id=example.com"));
        let req = request("analytics/overview", Some("30d"), None);
        assert_eq!(req.url().query(), Some("range=30d"));
    }

    #[test]
    fn site_only_requests_encode_the_id_and_omit_missing_filters() {
        for path in ["forms", "data/status"] {
            let req = request(path, None, Some("a&b c+d"));
            assert_eq!(req.url().query(), Some("site_id=a%26b+c%2Bd"));
            assert_eq!(request(path, None, None).url().query(), None);
        }
    }
}
