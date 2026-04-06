use serde::{Deserialize, Serialize};

/// A structured analytics query request (GA4-style)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryRequest {
    /// Site to query
    pub site_id: Option<String>,
    /// Date range
    pub date_range: DateRange,
    /// Dimensions to group by
    #[serde(default)]
    pub dimensions: Vec<Dimension>,
    /// Metrics to compute
    pub metrics: Vec<Metric>,
    /// Filters to apply
    #[serde(default)]
    pub filters: Vec<Filter>,
    /// Order results by
    #[serde(default)]
    pub order_by: Vec<OrderBy>,
    /// Maximum rows to return
    #[serde(default = "default_limit")]
    pub limit: usize,
    /// Offset for pagination
    #[serde(default)]
    pub offset: usize,
}

fn default_limit() -> usize {
    100
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DateRange {
    pub start: String,
    pub end: String,
}

/// Available dimensions for grouping
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dimension {
    Page,
    DeviceType,
    Browser,
    Os,
    Country,
    Referrer,
    UtmSource,
    UtmMedium,
    UtmCampaign,
    Date,
    Hour,
    DayOfWeek,
    IsBot,
    EntryPage,
    ExitPage,
}

/// Available metrics
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    Views,
    UniqueVisitors,
    Sessions,
    AvgSessionDuration,
    BounceRate,
    PagesPerSession,
    AvgTimeOnPage,
    AvgScrollDepth,
    FormSubmissions,
    AvgResponseTime,
}

/// Filter operators
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterOperator {
    Equals,
    NotEquals,
    Contains,
    NotContains,
    Regex,
    GreaterThan,
    LessThan,
}

/// A filter expression
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Filter {
    pub dimension: Dimension,
    pub operator: FilterOperator,
    pub value: String,
}

/// Order by clause
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBy {
    pub field: String,
    #[serde(default = "default_direction")]
    pub direction: SortDirection,
}

fn default_direction() -> SortDirection {
    SortDirection::Desc
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Query response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResponse {
    pub columns: Vec<String>,
    pub rows: Vec<serde_json::Value>,
    pub total_rows: usize,
    pub query_time_ms: u64,
}

/// Funnel step definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunnelStep {
    pub name: String,
    pub path: String,
}

/// Funnel analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunnelResult {
    pub steps: Vec<FunnelStepResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunnelStepResult {
    pub name: String,
    pub path: String,
    pub visitors: u64,
    pub conversion_rate: f64,
    pub drop_off_rate: f64,
}
