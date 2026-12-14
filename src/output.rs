use serde::Serialize;

use crate::models::envelope::ResponseEnvelope;
use crate::models::site::OutputFormat;

/// Render data in the requested output format
pub fn render<T: Serialize>(data: &T, format: OutputFormat) -> anyhow::Result<()> {
    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(data)?);
        }
        OutputFormat::Csv => {
            let value = serde_json::to_value(data)?;
            render_csv(&value)?;
        }
        OutputFormat::Table => {
            let value = serde_json::to_value(data)?;
            render_table(&value);
        }
    }
    Ok(())
}

/// Render a ResponseEnvelope. JSON renders the full envelope; table/CSV render only the data.
pub fn render_envelope<T: Serialize>(
    envelope: &ResponseEnvelope<T>,
    format: OutputFormat,
) -> anyhow::Result<()> {
    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(envelope)?);
        }
        OutputFormat::Csv => {
            let value = serde_json::to_value(&envelope.data)?;
            render_csv(&value)?;
        }
        OutputFormat::Table => {
            let value = serde_json::to_value(&envelope.data)?;
            render_table(&value);
        }
    }
    Ok(())
}

/// Render a JSON value as a CSV
fn render_csv(value: &serde_json::Value) -> anyhow::Result<()> {
    match value {
        serde_json::Value::Array(arr) if !arr.is_empty() => {
            let mut wtr = csv::Writer::from_writer(std::io::stdout());
            // Write headers from first object
            if let Some(obj) = arr[0].as_object() {
                let headers: Vec<&str> = obj.keys().map(|s| s.as_str()).collect();
                wtr.write_record(&headers)?;
                // Write each row
                for item in arr {
                    if let Some(obj) = item.as_object() {
                        let row: Vec<String> = headers
                            .iter()
                            .map(|h| {
                                obj.get(*h)
                                    .map(|v| match v {
                                        serde_json::Value::String(s) => s.clone(),
                                        other => other.to_string(),
                                    })
                                    .unwrap_or_default()
                            })
                            .collect();
                        wtr.write_record(&row)?;
                    }
                }
            }
            wtr.flush()?;
        }
        _ => {
            // For non-array values, just output as JSON
            println!("{}", serde_json::to_string_pretty(value)?);
        }
    }
    Ok(())
}

/// Render a JSON value as a table
fn render_table(value: &serde_json::Value) {
    match value {
        serde_json::Value::Array(arr) if !arr.is_empty() => {
            if let Some(first) = arr[0].as_object() {
                let mut table = comfy_table::Table::new();
                table.set_content_arrangement(comfy_table::ContentArrangement::Dynamic);

                // Headers
                let headers: Vec<&String> = first.keys().collect();
                table.set_header(headers.iter().map(|h| h.as_str()));

                // Rows
                for item in arr {
                    if let Some(obj) = item.as_object() {
                        let row: Vec<String> = headers
                            .iter()
                            .map(|h| {
                                obj.get(h.as_str())
                                    .map(|v| match v {
                                        serde_json::Value::String(s) => s.clone(),
                                        serde_json::Value::Null => "".to_string(),
                                        other => other.to_string(),
                                    })
                                    .unwrap_or_default()
                            })
                            .collect();
                        table.add_row(row);
                    }
                }

                println!("{table}");
            }
        }
        serde_json::Value::Object(obj) => {
            let mut table = comfy_table::Table::new();
            table.set_content_arrangement(comfy_table::ContentArrangement::Dynamic);
            table.set_header(["Field", "Value"]);
            for (key, value) in obj {
                let val = match value {
                    serde_json::Value::String(s) => s.clone(),
                    serde_json::Value::Null => "".to_string(),
                    serde_json::Value::Array(arr) => format!("{} items", arr.len()),
                    other => other.to_string(),
                };
                table.add_row([key.as_str(), &val]);
            }
            println!("{table}");
        }
        _ => {
            println!(
                "{}",
                serde_json::to_string_pretty(value).unwrap_or_default()
            );
        }
    }
}
