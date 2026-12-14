use axum::{Json, extract::State};

use crate::server::state::AppState;

/// Get real-time analytics (active users in last 5 minutes)
pub async fn realtime(State(state): State<AppState>) -> Json<serde_json::Value> {
    // Query recent engagement events (last 5 minutes)
    let repo = state.analytics_db.repository();
    let result = repo.query(
        r#"
        SELECT
            COUNT(DISTINCT session_id) as active_users,
            COUNT(DISTINCT page_path) as active_pages
        FROM engagement_events
        WHERE timestamp > NOW() - INTERVAL '5 minutes'
        "#,
        1,
    );

    let (active_users, active_pages) = match result {
        Ok(rows) if !rows.is_empty() => {
            let row = &rows[0];
            (
                row.get("active_users")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0),
                row.get("active_pages")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0),
            )
        }
        _ => (0, 0),
    };

    // Get top active pages
    let top_pages = repo
        .query(
            r#"
            SELECT page_path as page, COUNT(DISTINCT session_id) as users
            FROM engagement_events
            WHERE timestamp > NOW() - INTERVAL '5 minutes'
            GROUP BY page_path
            ORDER BY users DESC
            LIMIT 10
            "#,
            10,
        )
        .unwrap_or_default();

    Json(serde_json::json!({
        "active_users": active_users,
        "active_pages": active_pages,
        "top_pages": top_pages,
    }))
}
