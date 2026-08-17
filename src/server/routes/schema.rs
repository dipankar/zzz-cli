use axum::Json;

use crate::models::schema_info;

pub async fn dimensions() -> Json<serde_json::Value> {
    Json(serde_json::to_value(schema_info::dimensions()).unwrap())
}

pub async fn metrics() -> Json<serde_json::Value> {
    Json(serde_json::to_value(schema_info::metrics()).unwrap())
}

pub async fn tables() -> Json<serde_json::Value> {
    Json(serde_json::to_value(schema_info::tables()).unwrap())
}

pub async fn commands() -> Json<serde_json::Value> {
    Json(serde_json::to_value(schema_info::commands()).unwrap())
}
