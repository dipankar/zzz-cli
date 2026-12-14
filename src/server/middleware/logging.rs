use std::time::Instant;

use std::net::SocketAddr;

use axum::{
    extract::{ConnectInfo, Request, State},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use crate::models::analytics::{DeviceType, RequestLog};
use crate::server::state::AppState;
use crate::server::validate::{MAX_HEADER_VALUE_LEN, site_id_from_header, truncate};

/// Middleware that logs every request to DuckDB
pub async fn log_request(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let start = Instant::now();

    // Extract request info before passing to handler
    let method = request.method().to_string();
    let path = request.uri().path().to_string();
    let query_string = request
        .uri()
        .query()
        .map(|q| truncate(q.to_string(), MAX_HEADER_VALUE_LEN));
    let headers = request.headers().clone();

    // Client IP: first proxy header (X-Forwarded-For, X-Real-IP,
    // CF-Connecting-IP), else the TCP peer address. Used only transiently for
    // GeoIP and then hashed; never stored.
    let peer_ip = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|c| c.0.ip().to_string());
    let ip = headers
        .get("x-forwarded-for")
        .or_else(|| headers.get("x-real-ip"))
        .or_else(|| headers.get("cf-connecting-ip"))
        .and_then(|h| h.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or(peer_ip)
        .unwrap_or_else(|| "unknown".to_string());

    let user_agent = headers
        .get("user-agent")
        .and_then(|h| h.to_str().ok())
        .map(|s| truncate(s.to_string(), MAX_HEADER_VALUE_LEN));

    let referrer = headers
        .get("referer")
        .and_then(|h| h.to_str().ok())
        .map(|s| truncate(s.to_string(), MAX_HEADER_VALUE_LEN));

    let origin = headers
        .get("origin")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());

    let host = headers
        .get("host")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());

    // CDN-provided country code (fallback if no GeoIP)
    let cdn_country_code = headers
        .get("cf-ipcountry")
        .or_else(|| headers.get("x-vercel-ip-country"))
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());

    // Run handler
    let response = next.run(request).await;

    let elapsed = start.elapsed();
    let status = response.status().as_u16();

    // Derive site_id from Origin, else Host. Header values are untrusted, so
    // anything that is not a plain hostname becomes "unknown".
    let site_id = origin
        .as_deref()
        .and_then(site_id_from_header)
        .or_else(|| host.as_deref().and_then(site_id_from_header))
        .unwrap_or_else(|| "unknown".to_string());

    // GeoIP lookup (before hashing, using raw IP)
    // Fallback chain: MaxMind .mmdb → CDN headers → None
    let (country_code, city) = if let Some(ref geoip) = state.geoip {
        let geo = geoip.lookup(&ip);
        (geo.country_code.or(cdn_country_code), geo.city)
    } else {
        (cdn_country_code, None)
    };

    // Pseudonymise the IP with a keyed hash (daily-rotating if configured)
    let ip_hash = state.ip_hasher.hash(&ip);
    drop(ip);

    // Parse user agent
    let (browser, browser_version, os, os_version, device_type, is_bot) =
        parse_user_agent(user_agent.as_deref());

    // Extract referrer domain
    let referrer_domain = referrer.as_deref().and_then(|r| {
        url::Url::parse(r)
            .ok()
            .and_then(|u| u.host_str().map(|s| s.to_string()))
    });

    // Extract UTM params
    let utm = extract_utm(query_string.as_deref());

    let log = RequestLog {
        id: Uuid::new_v4(),
        site_id,
        timestamp: chrono::Utc::now(),
        method,
        path: path.clone(),
        query_string,
        ip_hash,
        user_agent,
        browser,
        browser_version,
        os,
        os_version,
        device_type,
        is_bot,
        referrer,
        referrer_domain,
        utm_source: utm.0,
        utm_medium: utm.1,
        utm_campaign: utm.2,
        utm_term: utm.3,
        utm_content: utm.4,
        country_code,
        city,
        status_code: status,
        response_time_ms: elapsed.as_millis() as u32,
        response_size_bytes: 0,
    };

    // Record — don't block the response
    let repo = state.analytics_db.repository();
    if let Err(e) = repo.record_request(&log) {
        tracing::warn!("Failed to log request for {}: {}", path, e);
    }

    response
}

fn parse_user_agent(
    ua: Option<&str>,
) -> (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    DeviceType,
    bool,
) {
    let ua = match ua {
        Some(ua) => ua,
        None => return (None, None, None, None, DeviceType::Unknown, false),
    };

    let parser = woothee::parser::Parser::new();
    match parser.parse(ua) {
        Some(result) => {
            let is_bot = result.category == "crawler";
            let device = if is_bot {
                DeviceType::Bot
            } else if ua.contains("Mobile") || ua.contains("Android") {
                DeviceType::Mobile
            } else if ua.contains("Tablet") || ua.contains("iPad") {
                DeviceType::Tablet
            } else {
                DeviceType::Desktop
            };
            (
                Some(result.name.to_string()),
                Some(result.version.to_string()),
                Some(result.os.to_string()),
                Some(result.os_version.to_string()),
                device,
                is_bot,
            )
        }
        None => (None, None, None, None, DeviceType::Unknown, false),
    }
}

/// (utm_source, utm_medium, utm_campaign, utm_term, utm_content)
type UtmParams = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

fn extract_utm(query: Option<&str>) -> UtmParams {
    let query = match query {
        Some(q) => q,
        None => return (None, None, None, None, None),
    };

    let params: std::collections::HashMap<_, _> = query
        .split('&')
        .filter_map(|p| {
            let mut parts = p.splitn(2, '=');
            Some((parts.next()?, parts.next().unwrap_or("")))
        })
        .collect();

    (
        params.get("utm_source").map(|s| s.to_string()),
        params.get("utm_medium").map(|s| s.to_string()),
        params.get("utm_campaign").map(|s| s.to_string()),
        params.get("utm_term").map(|s| s.to_string()),
        params.get("utm_content").map(|s| s.to_string()),
    )
}
