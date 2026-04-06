use serde::{Deserialize, Serialize};

/// Google Search Console row from Search Analytics API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GscRow {
    pub query: Option<String>,
    pub page: Option<String>,
    pub country: Option<String>,
    pub device: Option<String>,
    pub date: Option<String>,
    pub clicks: f64,
    pub impressions: f64,
    pub ctr: f64,
    pub position: f64,
}

/// Aggregated GSC page summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GscPageSummary {
    pub page: String,
    pub clicks: f64,
    pub impressions: f64,
    pub ctr: f64,
    pub avg_position: f64,
}

/// Aggregated GSC query summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GscQuerySummary {
    pub query: String,
    pub clicks: f64,
    pub impressions: f64,
    pub ctr: f64,
    pub avg_position: f64,
}

/// Bing Webmaster query stats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BingQueryStats {
    pub query: String,
    pub date: String,
    pub impressions: u64,
    pub clicks: u64,
    pub avg_click_position: f64,
    pub avg_impression_position: f64,
}

/// Bing Webmaster page stats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BingPageStats {
    pub page: String,
    pub date: String,
    pub impressions: u64,
    pub clicks: u64,
}
