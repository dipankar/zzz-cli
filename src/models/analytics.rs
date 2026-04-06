use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Device type for analytics
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceType {
    Desktop,
    Mobile,
    Tablet,
    Bot,
    Unknown,
}

impl Default for DeviceType {
    fn default() -> Self {
        Self::Unknown
    }
}

impl std::fmt::Display for DeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Desktop => write!(f, "desktop"),
            Self::Mobile => write!(f, "mobile"),
            Self::Tablet => write!(f, "tablet"),
            Self::Bot => write!(f, "bot"),
            Self::Unknown => write!(f, "unknown"),
        }
    }
}

/// Server-side request log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestLog {
    pub id: Uuid,
    pub site_id: String,
    pub timestamp: DateTime<Utc>,

    // Request details
    pub method: String,
    pub path: String,
    pub query_string: Option<String>,

    // Client identification (privacy-first: no raw IP stored)
    pub ip_hash: String,
    pub user_agent: Option<String>,

    // Parsed user agent
    pub browser: Option<String>,
    pub browser_version: Option<String>,
    pub os: Option<String>,
    pub os_version: Option<String>,
    pub device_type: DeviceType,
    pub is_bot: bool,

    // Traffic source
    pub referrer: Option<String>,
    pub referrer_domain: Option<String>,

    // UTM parameters
    pub utm_source: Option<String>,
    pub utm_medium: Option<String>,
    pub utm_campaign: Option<String>,
    pub utm_term: Option<String>,
    pub utm_content: Option<String>,

    // Geolocation
    pub country_code: Option<String>,
    pub city: Option<String>,

    // Response
    pub status_code: u16,
    pub response_time_ms: u32,
    pub response_size_bytes: u64,
}

/// Client-side engagement event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngagementEvent {
    pub id: Uuid,
    pub site_id: String,
    pub session_id: String,
    pub page_path: String,
    pub event_type: EngagementType,
    pub event_data: serde_json::Value,
    pub timestamp: DateTime<Utc>,
}

/// Types of engagement events
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngagementType {
    ScrollDepth,
    TimeOnPage,
    LinkClick,
    ExternalClick,
    ElementVisible,
    PageView,
}

impl std::fmt::Display for EngagementType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ScrollDepth => write!(f, "scroll_depth"),
            Self::TimeOnPage => write!(f, "time_on_page"),
            Self::LinkClick => write!(f, "link_click"),
            Self::ExternalClick => write!(f, "external_click"),
            Self::ElementVisible => write!(f, "element_visible"),
            Self::PageView => write!(f, "pageview"),
        }
    }
}

/// Form submission record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormSubmission {
    pub id: Uuid,
    pub site_id: String,
    pub form_id: String,
    pub session_id: Option<String>,
    pub page_path: Option<String>,
    pub form_data: serde_json::Value,
    pub ip_hash: Option<String>,
    pub timestamp: DateTime<Utc>,
}

/// Device breakdown for analytics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeviceBreakdown {
    pub desktop: u64,
    pub mobile: u64,
    pub tablet: u64,
    pub bot: u64,
}

/// Analytics overview response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyticsOverview {
    pub period: String,
    pub total_pageviews: u64,
    pub unique_visitors: u64,
    pub avg_session_duration: f64,
    pub bounce_rate: f64,
    pub top_pages: Vec<PageViewCount>,
    pub top_referrers: Vec<ReferrerCount>,
    pub traffic_by_day: Vec<DailyTraffic>,
    pub device_breakdown: DeviceBreakdown,
}

/// Page view count for top pages
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageViewCount {
    pub path: String,
    pub views: u64,
    pub unique: u64,
}

/// Referrer count
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferrerCount {
    pub domain: String,
    pub count: u64,
}

/// Daily traffic data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyTraffic {
    pub date: String,
    pub views: u64,
    pub unique: u64,
}
