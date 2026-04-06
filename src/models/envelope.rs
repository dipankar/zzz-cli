use serde::{Deserialize, Serialize};

/// Self-describing response envelope for agent consumption.
/// JSON mode renders the full envelope; table/CSV modes render only `data`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseEnvelope<T: Serialize> {
    pub api_version: &'static str,
    /// Command that produced this result (e.g. "insights.top-content")
    pub command: String,
    /// Time range this data covers
    pub period: Period,
    /// The actual data payload
    pub data: T,
    /// Column/field metadata describing units and descriptions
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub schema: Vec<FieldMeta>,
    /// Timing, row count, and next-step hints
    pub meta: ResponseMeta,
}

impl<T: Serialize> ResponseEnvelope<T> {
    pub fn new(command: &str, period: Period, data: T) -> Self {
        Self {
            api_version: "1",
            command: command.to_string(),
            period,
            data,
            schema: Vec::new(),
            meta: ResponseMeta::default(),
        }
    }

    pub fn with_schema(mut self, schema: Vec<FieldMeta>) -> Self {
        self.schema = schema;
        self
    }

    pub fn with_meta(mut self, meta: ResponseMeta) -> Self {
        self.meta = meta;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Period {
    pub start: String,
    pub end: String,
    pub label: String,
}

impl Period {
    pub fn from_range(range: &str) -> Self {
        let days = range
            .strip_suffix('d')
            .and_then(|n| n.parse::<i64>().ok())
            .unwrap_or(30);
        let end = chrono::Utc::now();
        let start = end - chrono::Duration::days(days);
        Self {
            start: start.format("%Y-%m-%d").to_string(),
            end: end.format("%Y-%m-%d").to_string(),
            label: range.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldMeta {
    pub name: String,
    pub description: String,
    pub unit: FieldUnit,
    #[serde(default)]
    pub sortable: bool,
}

impl FieldMeta {
    pub fn new(name: &str, description: &str, unit: FieldUnit) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            unit,
            sortable: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldUnit {
    Count,
    Percentage,
    Seconds,
    Milliseconds,
    Score,
    Text,
    Date,
    Bytes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseMeta {
    pub total_rows: usize,
    pub query_time_ms: u64,
    pub generated_at: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub suggested_next: Vec<String>,
}

impl Default for ResponseMeta {
    fn default() -> Self {
        Self {
            total_rows: 0,
            query_time_ms: 0,
            generated_at: chrono::Utc::now().to_rfc3339(),
            suggested_next: Vec::new(),
        }
    }
}

/// For period comparison output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonRow {
    pub key: String,
    pub current: serde_json::Value,
    pub previous: serde_json::Value,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<FieldChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldChange {
    pub field: String,
    pub current_value: f64,
    pub previous_value: f64,
    pub absolute_change: f64,
    pub percent_change: f64,
    pub direction: ChangeDirection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeDirection {
    Up,
    Down,
    Flat,
}
