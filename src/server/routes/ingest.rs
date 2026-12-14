//! Public ingestion endpoints used by analytics.js and server-side senders.
//!
//! Bodies are parsed as JSON regardless of `Content-Type`: browsers send
//! `navigator.sendBeacon(url, string)` as `text/plain;charset=UTF-8`, and a
//! beacon with `application/json` would require a CORS preflight that
//! `sendBeacon` cannot perform. Every field is validated and bounded (see
//! `server::validate`); invalid input gets a 400 with a JSON error body.

use axum::{
    Json,
    body::Bytes,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use crate::models::analytics::{EngagementEvent, EngagementType, FormSubmission};
use crate::server::state::AppState;
use crate::server::validate::{
    self, MAX_EVENT_DATA_BYTES, MAX_FORM_DATA_BYTES, MAX_HEADER_VALUE_LEN,
};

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
    #[serde(default)]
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

/// A 400 response with a stable JSON error body.
pub struct BadRequest(String);

impl IntoResponse for BadRequest {
    fn into_response(self) -> Response {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": { "code": "invalid_request", "message": self.0 }
            })),
        )
            .into_response()
    }
}

fn bad(msg: impl Into<String>) -> BadRequest {
    BadRequest(msg.into())
}

fn parse_body<T: DeserializeOwned>(body: &Bytes) -> Result<T, BadRequest> {
    serde_json::from_slice(body).map_err(|e| bad(format!("invalid JSON body: {e}")))
}

fn site_id_or_default(site_id: Option<String>) -> Result<String, BadRequest> {
    match site_id {
        None => Ok("unknown".to_string()),
        Some(s) => {
            let s = s.to_ascii_lowercase();
            if validate::is_valid_site_id(&s) {
                Ok(s)
            } else {
                Err(bad(
                    "invalid site_id (allowed: letters, digits, . - _ : [ ], max 253 chars)",
                ))
            }
        }
    }
}

fn check_session_and_path(session_id: &str, page_path: &str) -> Result<(), BadRequest> {
    if !validate::is_valid_session_id(session_id) {
        return Err(bad("invalid session_id (1-128 visible ASCII chars)"));
    }
    if !validate::is_valid_page_path(page_path) {
        return Err(bad(
            "invalid page_path (1-2048 chars, no control characters)",
        ));
    }
    Ok(())
}

fn json_size(v: &serde_json::Value) -> usize {
    serde_json::to_vec(v).map(|b| b.len()).unwrap_or(usize::MAX)
}

fn parse_event_type(s: &str) -> Option<EngagementType> {
    Some(match s {
        "pageview" => EngagementType::PageView,
        "scroll_depth" => EngagementType::ScrollDepth,
        "time_on_page" => EngagementType::TimeOnPage,
        "link_click" => EngagementType::LinkClick,
        "external_click" => EngagementType::ExternalClick,
        "element_visible" => EngagementType::ElementVisible,
        _ => return None,
    })
}

fn stored(result: crate::error::Result<()>, what: &str) -> Response {
    match result {
        Ok(()) => StatusCode::OK.into_response(),
        Err(e) => {
            tracing::error!("Failed to record {}: {}", what, e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// Record a page view
pub async fn record_pageview(State(state): State<AppState>, body: Bytes) -> Response {
    let req: PageViewRequest = match parse_body(&body) {
        Ok(r) => r,
        Err(e) => return e.into_response(),
    };
    let site_id = match site_id_or_default(req.site_id) {
        Ok(s) => s,
        Err(e) => return e.into_response(),
    };
    if let Err(e) = check_session_and_path(&req.session_id, &req.page_path) {
        return e.into_response();
    }
    let event = EngagementEvent {
        id: Uuid::new_v4(),
        site_id,
        session_id: req.session_id,
        page_path: req.page_path,
        event_type: EngagementType::PageView,
        event_data: serde_json::json!({
            "referrer": req.referrer.map(|s| validate::truncate(s, MAX_HEADER_VALUE_LEN)),
            "user_agent": req.user_agent.map(|s| validate::truncate(s, MAX_HEADER_VALUE_LEN)),
        }),
        timestamp: chrono::Utc::now(),
    };
    stored(
        state.analytics_db.repository().record_event(&event),
        "pageview",
    )
}

/// Record an engagement event
pub async fn record_event(State(state): State<AppState>, body: Bytes) -> Response {
    let req: EventRequest = match parse_body(&body) {
        Ok(r) => r,
        Err(e) => return e.into_response(),
    };
    let site_id = match site_id_or_default(req.site_id) {
        Ok(s) => s,
        Err(e) => return e.into_response(),
    };
    if let Err(e) = check_session_and_path(&req.session_id, &req.page_path) {
        return e.into_response();
    }
    let Some(event_type) = parse_event_type(&req.event_type) else {
        return bad(format!(
            "unknown event_type '{}' (expected pageview, scroll_depth, time_on_page, link_click, external_click, element_visible)",
            validate::truncate(req.event_type, 64)
        ))
        .into_response();
    };
    if json_size(&req.event_data) > MAX_EVENT_DATA_BYTES {
        return bad(format!("event_data exceeds {MAX_EVENT_DATA_BYTES} bytes")).into_response();
    }

    let event = EngagementEvent {
        id: Uuid::new_v4(),
        site_id,
        session_id: req.session_id,
        page_path: req.page_path,
        event_type,
        event_data: req.event_data,
        timestamp: chrono::Utc::now(),
    };
    stored(
        state.analytics_db.repository().record_event(&event),
        "event",
    )
}

/// Submit a form
pub async fn submit_form(
    State(state): State<AppState>,
    Path(form_id): Path<String>,
    body: Bytes,
) -> Response {
    if !validate::is_valid_form_id(&form_id) {
        return bad("invalid form_id (letters, digits, . - _, max 128 chars)").into_response();
    }
    let req: FormRequest = match parse_body(&body) {
        Ok(r) => r,
        Err(e) => return e.into_response(),
    };
    let site_id = match site_id_or_default(req.site_id) {
        Ok(s) => s,
        Err(e) => return e.into_response(),
    };
    if let Some(sid) = &req.session_id {
        if !validate::is_valid_session_id(sid) {
            return bad("invalid session_id").into_response();
        }
    }
    if let Some(p) = &req.page_path {
        if !validate::is_valid_page_path(p) {
            return bad("invalid page_path").into_response();
        }
    }
    if !req.form_data.is_object() {
        return bad("form_data must be a JSON object").into_response();
    }
    if json_size(&req.form_data) > MAX_FORM_DATA_BYTES {
        return bad(format!("form_data exceeds {MAX_FORM_DATA_BYTES} bytes")).into_response();
    }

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
    stored(
        state.analytics_db.repository().record_form(&submission),
        "form submission",
    )
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    use crate::config::CollectorConfig;
    use crate::db::connection::AnalyticsDb;
    use crate::server::app::create_app;
    use crate::server::state::AppState;

    fn app_with(config: CollectorConfig) -> (axum::Router, AppState) {
        let state = AppState::new(AnalyticsDb::in_memory().unwrap(), config, None);
        (create_app(state.clone()), state)
    }

    fn post(uri: &str, content_type: &str, body: impl Into<Body>) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri(uri)
            .header("content-type", content_type)
            .body(body.into())
            .unwrap()
    }

    fn count(state: &AppState, table: &str) -> i64 {
        let conn = state.analytics_db.connection();
        let conn = conn.lock().unwrap();
        conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    }

    const PAGEVIEW: &str =
        r#"{"session_id":"0b6f9d1e-3c4a","site_id":"Example.com","page_path":"/blog/x"}"#;

    #[tokio::test]
    async fn sendbeacon_text_plain_body_is_accepted() {
        let (app, state) = app_with(CollectorConfig::default());
        let resp = app
            .oneshot(post(
                "/api/analytics/pageview",
                "text/plain;charset=UTF-8",
                PAGEVIEW,
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(count(&state, "engagement_events"), 1);
        let site: String = state
            .analytics_db
            .connection()
            .lock()
            .unwrap()
            .query_row("SELECT site_id FROM engagement_events", [], |r| r.get(0))
            .unwrap();
        assert_eq!(site, "example.com");
    }

    #[tokio::test]
    async fn invalid_site_id_is_rejected() {
        let (app, state) = app_with(CollectorConfig::default());
        let body = r#"{"session_id":"s","site_id":"victim.com/data","page_path":"/"}"#;
        let resp = app
            .oneshot(post("/api/analytics/pageview", "application/json", body))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        assert_eq!(count(&state, "engagement_events"), 0);
    }

    #[tokio::test]
    async fn unknown_event_type_and_bad_json_are_rejected() {
        let (app, _) = app_with(CollectorConfig::default());
        let body = r#"{"session_id":"s","page_path":"/","event_type":"nope","event_data":{}}"#;
        let resp = app
            .clone()
            .oneshot(post("/api/analytics/event", "application/json", body))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        let resp = app
            .oneshot(post(
                "/api/analytics/event",
                "application/json",
                "{not json",
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn oversized_body_is_rejected() {
        let (app, state) = app_with(CollectorConfig::default());
        let big = format!(
            r#"{{"session_id":"s","page_path":"/","event_type":"link_click","event_data":{{"x":"{}"}}}}"#,
            "a".repeat(100 * 1024)
        );
        let resp = app
            .oneshot(post("/api/analytics/event", "application/json", big))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(count(&state, "engagement_events"), 0);
    }

    #[tokio::test]
    async fn form_requires_object_and_valid_id() {
        let (app, state) = app_with(CollectorConfig::default());
        let resp = app
            .clone()
            .oneshot(post(
                "/api/forms/contact",
                "application/json",
                r#"{"form_data":{"name":"x"}}"#,
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let resp = app
            .oneshot(post(
                "/api/forms/contact",
                "application/json",
                r#"{"form_data":"x"}"#,
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        assert_eq!(count(&state, "form_submissions"), 1);
    }

    #[tokio::test]
    async fn ingest_requires_auth_is_enforced() {
        let mut config = CollectorConfig::default();
        config.auth.ingest_requires_auth = true;
        config.auth.keys = vec!["k1".into()];
        let (app, _) = app_with(config);
        let resp = app
            .clone()
            .oneshot(post(
                "/api/analytics/pageview",
                "application/json",
                PAGEVIEW,
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
        let mut req = post("/api/analytics/pageview", "application/json", PAGEVIEW);
        req.headers_mut()
            .insert("authorization", "Bearer k1".parse().unwrap());
        assert_eq!(app.oneshot(req).await.unwrap().status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn request_log_stores_hash_not_raw_ip() {
        let (app, state) = app_with(CollectorConfig::default());
        let mut req = post("/api/analytics/pageview", "application/json", PAGEVIEW);
        req.headers_mut()
            .insert("x-forwarded-for", "203.0.113.42".parse().unwrap());
        req.headers_mut()
            .insert("host", "evil/../x".parse().unwrap());
        app.oneshot(req).await.unwrap();
        let conn = state.analytics_db.connection();
        let conn = conn.lock().unwrap();
        let (hash, site): (String, String) = conn
            .query_row("SELECT ip_hash, site_id FROM request_logs", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!(hash.len(), 64);
        assert!(!hash.contains("203.0.113.42"));
        assert_eq!(site, "unknown");
    }
}
