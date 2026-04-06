use axum::{extract::State, http::StatusCode, Json};
use serde::Deserialize;
use uuid::Uuid;

use crate::models::analytics::{EngagementEvent, EngagementType, FormSubmission};
use crate::server::state::AppState;

#[derive(Debug, Deserialize)]
pub struct PageViewRequest {
    pub session_id: String,
    pub page_path: String,
    #[serde(default)]
    pub site_id: Option<String>,
    pub referrer: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct EventRequest {
    pub session_id: String,
    pub page_path: String,
    #[serde(default)]
    pub site_id: Option<String>,
    pub event_type: String,
    pub event_data: serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct FormRequest {
    #[serde(default)]
    pub site_id: Option<String>,
    pub session_id: Option<String>,
    pub page_path: Option<String>,
    pub form_data: serde_json::Value,
}

/// Record a page view
pub async fn record_pageview(
    State(state): State<AppState>,
    Json(req): Json<PageViewRequest>,
) -> StatusCode {
    let site_id = req.site_id.unwrap_or_else(|| "unknown".to_string());
    let event = EngagementEvent {
        id: Uuid::new_v4(),
        site_id,
        session_id: req.session_id,
        page_path: req.page_path,
        event_type: EngagementType::PageView,
        event_data: serde_json::json!({
            "referrer": req.referrer,
            "user_agent": req.user_agent,
        }),
        timestamp: chrono::Utc::now(),
    };

    let repo = state.analytics_db.repository();
    match repo.record_event(&event) {
        Ok(_) => StatusCode::OK,
        Err(e) => {
            tracing::error!("Failed to record pageview: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

/// Record an engagement event
pub async fn record_event(
    State(state): State<AppState>,
    Json(req): Json<EventRequest>,
) -> StatusCode {
    let site_id = req.site_id.unwrap_or_else(|| "unknown".to_string());
    let event_type = match req.event_type.as_str() {
        "scroll_depth" => EngagementType::ScrollDepth,
        "time_on_page" => EngagementType::TimeOnPage,
        "link_click" => EngagementType::LinkClick,
        "external_click" => EngagementType::ExternalClick,
        "pageview" => EngagementType::PageView,
        _ => EngagementType::ElementVisible,
    };

    let event = EngagementEvent {
        id: Uuid::new_v4(),
        site_id,
        session_id: req.session_id,
        page_path: req.page_path,
        event_type,
        event_data: req.event_data,
        timestamp: chrono::Utc::now(),
    };

    let repo = state.analytics_db.repository();
    match repo.record_event(&event) {
        Ok(_) => StatusCode::OK,
        Err(e) => {
            tracing::error!("Failed to record event: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

/// Submit a form
pub async fn submit_form(
    State(state): State<AppState>,
    axum::extract::Path(form_id): axum::extract::Path<String>,
    Json(req): Json<FormRequest>,
) -> StatusCode {
    let site_id = req.site_id.unwrap_or_else(|| "unknown".to_string());
    let submission = FormSubmission {
        id: Uuid::new_v4(),
        site_id,
        form_id,
        session_id: req.session_id,
        page_path: req.page_path,
        form_data: req.form_data,
        ip_hash: None,
        timestamp: chrono::Utc::now(),
    };

    let repo = state.analytics_db.repository();
    match repo.record_form(&submission) {
        Ok(_) => StatusCode::OK,
        Err(e) => {
            tracing::error!("Failed to record form submission: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}
