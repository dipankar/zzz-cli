use anyhow::Result;

use crate::models::envelope::{FieldMeta, FieldUnit, Period, ResponseEnvelope, ResponseMeta};
use crate::models::schema_info;
use crate::models::site::OutputFormat;
use crate::output;

pub async fn dimensions(_site: Option<&str>, format: OutputFormat) -> Result<()> {
    let data = schema_info::dimensions();
    let envelope = ResponseEnvelope::new(
        "schema.dimensions",
        Period {
            start: String::new(),
            end: String::new(),
            label: "n/a".into(),
        },
        &data,
    )
    .with_schema(vec![
        FieldMeta::new("name", "Dimension name for use in queries", FieldUnit::Text),
        FieldMeta::new("column", "DuckDB column name", FieldUnit::Text),
        FieldMeta::new("table", "Source table", FieldUnit::Text),
        FieldMeta::new(
            "description",
            "What this dimension represents",
            FieldUnit::Text,
        ),
    ])
    .with_meta(ResponseMeta {
        total_rows: data.len(),
        ..Default::default()
    });
    output::render_envelope(&envelope, format)?;
    Ok(())
}

pub async fn metrics(_site: Option<&str>, format: OutputFormat) -> Result<()> {
    let data = schema_info::metrics();
    let envelope = ResponseEnvelope::new(
        "schema.metrics",
        Period {
            start: String::new(),
            end: String::new(),
            label: "n/a".into(),
        },
        &data,
    )
    .with_schema(vec![
        FieldMeta::new("name", "Metric name for use in queries", FieldUnit::Text),
        FieldMeta::new("unit", "Unit of measurement", FieldUnit::Text),
        FieldMeta::new("description", "What this metric measures", FieldUnit::Text),
        FieldMeta::new(
            "requires_table",
            "DuckDB table this metric queries",
            FieldUnit::Text,
        ),
    ])
    .with_meta(ResponseMeta {
        total_rows: data.len(),
        ..Default::default()
    });
    output::render_envelope(&envelope, format)?;
    Ok(())
}

pub async fn filters(format: OutputFormat) -> Result<()> {
    let data = schema_info::filters();
    let envelope = ResponseEnvelope::new(
        "schema.filters",
        Period {
            start: String::new(),
            end: String::new(),
            label: "n/a".into(),
        },
        &data,
    )
    .with_meta(ResponseMeta {
        total_rows: data.len(),
        ..Default::default()
    });
    output::render_envelope(&envelope, format)?;
    Ok(())
}

pub async fn tables(_site: Option<&str>, format: OutputFormat) -> Result<()> {
    let data = schema_info::tables();
    let envelope = ResponseEnvelope::new(
        "schema.tables",
        Period {
            start: String::new(),
            end: String::new(),
            label: "n/a".into(),
        },
        &data,
    )
    .with_meta(ResponseMeta {
        total_rows: data.len(),
        ..Default::default()
    });
    output::render_envelope(&envelope, format)?;
    Ok(())
}

pub async fn commands(format: OutputFormat) -> Result<()> {
    let data = schema_info::commands();
    let envelope = ResponseEnvelope::new(
        "schema.commands",
        Period {
            start: String::new(),
            end: String::new(),
            label: "n/a".into(),
        },
        &data,
    )
    .with_schema(vec![
        FieldMeta::new("command", "CLI command to execute", FieldUnit::Text),
        FieldMeta::new("description", "What the command does", FieldUnit::Text),
        FieldMeta::new("example", "Example invocation", FieldUnit::Text),
    ])
    .with_meta(ResponseMeta {
        total_rows: data.len(),
        ..Default::default()
    });
    output::render_envelope(&envelope, format)?;
    Ok(())
}
