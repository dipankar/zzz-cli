use chrono::{DateTime, Utc};
use regex::Regex;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::geoip::GeoIpLookup;
use crate::models::analytics::{DeviceType, RequestLog};

/// Supported log formats
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum LogFormat {
    /// Auto-detect format
    Auto,
    /// Apache/nginx Combined Log Format
    Combined,
    /// JSON structured logs (Caddy, structured nginx)
    Json,
}

/// Parse a single log line into a RequestLog, or None if unparseable
pub fn parse_line(line: &str, format: LogFormat, site_id: &str, geoip: Option<&GeoIpLookup>, daily_salt: bool) -> Option<RequestLog> {
    match format {
        LogFormat::Auto => parse_json_line(line, site_id, geoip, daily_salt).or_else(|| parse_combined_line(line, site_id, geoip, daily_salt)),
        LogFormat::Combined => parse_combined_line(line, site_id, geoip, daily_salt),
        LogFormat::Json => parse_json_line(line, site_id, geoip, daily_salt),
    }
}

fn parse_combined_line(line: &str, site_id: &str, geoip: Option<&GeoIpLookup>, daily_salt: bool) -> Option<RequestLog> {
    // Combined Log Format:
    // 203.0.113.42 - - [05/Apr/2026:10:15:30 +0000] "GET /path HTTP/1.1" 200 4523 "referer" "user-agent"
    let re = Regex::new(
        r#"^(\S+) \S+ \S+ \[([^\]]+)\] "(\S+) (\S+) \S+" (\d+) (\d+|-) "([^"]*)" "([^"]*)""#,
    )
    .ok()?;

    let caps = re.captures(line)?;

    let ip = caps.get(1)?.as_str();
    let timestamp_str = caps.get(2)?.as_str();
    let method = caps.get(3)?.as_str();
    let path = caps.get(4)?.as_str();
    let status: u16 = caps.get(5)?.as_str().parse().ok()?;
    let size: u64 = caps.get(6)?.as_str().parse().unwrap_or(0);
    let referrer = caps.get(7)?.as_str();
    let user_agent = caps.get(8)?.as_str();

    let timestamp = parse_clf_timestamp(timestamp_str)?;

    // GeoIP lookup before hashing
    let (country_code, city) = geoip
        .map(|g| { let r = g.lookup(ip); (r.country_code, r.city) })
        .unwrap_or((None, None));

    let ip_hash = hash_ip(ip, daily_salt);
    let (browser, browser_version, os, os_version, device_type, is_bot) =
        parse_user_agent(user_agent);

    let referrer_domain = if referrer == "-" || referrer.is_empty() {
        None
    } else {
        url::Url::parse(referrer)
            .ok()
            .and_then(|u| u.host_str().map(|s| s.to_string()))
    };

    let (path_part, query_string) = if let Some(idx) = path.find('?') {
        (&path[..idx], Some(path[idx + 1..].to_string()))
    } else {
        (path, None)
    };

    Some(RequestLog {
        id: Uuid::new_v4(),
        site_id: site_id.to_string(),
        timestamp,
        method: method.to_string(),
        path: path_part.to_string(),
        query_string,
        ip_hash,
        user_agent: Some(user_agent.to_string()),
        browser,
        browser_version,
        os,
        os_version,
        device_type,
        is_bot,
        referrer: if referrer == "-" {
            None
        } else {
            Some(referrer.to_string())
        },
        referrer_domain,
        utm_source: None,
        utm_medium: None,
        utm_campaign: None,
        utm_term: None,
        utm_content: None,
        country_code,
        city,
        status_code: status,
        response_time_ms: 0,
        response_size_bytes: size,
    })
}

fn parse_json_line(line: &str, site_id: &str, geoip: Option<&GeoIpLookup>, daily_salt: bool) -> Option<RequestLog> {
    let v: serde_json::Value = serde_json::from_str(line).ok()?;
    let obj = v.as_object()?;

    let ip = obj
        .get("remote_ip")
        .or_else(|| obj.get("remote_addr"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");

    let timestamp = obj
        .get("time")
        .or_else(|| obj.get("ts"))
        .or_else(|| obj.get("timestamp"))
        .and_then(|v| {
            if let Some(s) = v.as_str() {
                DateTime::parse_from_rfc3339(s)
                    .map(|d| d.with_timezone(&Utc))
                    .ok()
            } else if let Some(f) = v.as_f64() {
                DateTime::from_timestamp(f as i64, 0)
            } else {
                None
            }
        })
        .unwrap_or_else(Utc::now);

    let method = obj
        .get("method")
        .and_then(|v| v.as_str())
        .unwrap_or("GET");
    let path = obj
        .get("uri")
        .or_else(|| obj.get("path"))
        .or_else(|| obj.get("request_uri"))
        .and_then(|v| v.as_str())
        .unwrap_or("/");
    let status = obj
        .get("status")
        .and_then(|v| v.as_u64())
        .unwrap_or(200) as u16;
    let size = obj
        .get("size")
        .or_else(|| obj.get("body_bytes_sent"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let user_agent = obj
        .get("user_agent")
        .or_else(|| obj.get("http_user_agent"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let referrer = obj
        .get("referer")
        .or_else(|| obj.get("http_referer"))
        .and_then(|v| v.as_str());
    let duration_s = obj
        .get("duration")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);

    // GeoIP lookup before hashing
    let (country_code, city) = geoip
        .map(|g| { let r = g.lookup(ip); (r.country_code, r.city) })
        .unwrap_or((None, None));

    let ip_hash = hash_ip(ip, daily_salt);
    let (browser, browser_version, os, os_version, device_type, is_bot) =
        parse_user_agent(user_agent);

    let referrer_domain = referrer.and_then(|r| {
        url::Url::parse(r)
            .ok()
            .and_then(|u| u.host_str().map(|s| s.to_string()))
    });

    Some(RequestLog {
        id: Uuid::new_v4(),
        site_id: site_id.to_string(),
        timestamp,
        method: method.to_string(),
        path: path.to_string(),
        query_string: None,
        ip_hash,
        user_agent: Some(user_agent.to_string()),
        browser,
        browser_version,
        os,
        os_version,
        device_type,
        is_bot,
        referrer: referrer.map(|s| s.to_string()),
        referrer_domain,
        utm_source: None,
        utm_medium: None,
        utm_campaign: None,
        utm_term: None,
        utm_content: None,
        country_code,
        city,
        status_code: status,
        response_time_ms: (duration_s * 1000.0) as u32,
        response_size_bytes: size,
    })
}

fn parse_clf_timestamp(s: &str) -> Option<DateTime<Utc>> {
    // Format: 05/Apr/2026:10:15:30 +0000
    DateTime::parse_from_str(s, "%d/%b/%Y:%H:%M:%S %z")
        .map(|d| d.with_timezone(&Utc))
        .ok()
}

fn hash_ip(ip: &str, daily_salt: bool) -> String {
    let input = if daily_salt {
        format!("{}:{}", ip, chrono::Utc::now().format("%Y-%m-%d"))
    } else {
        ip.to_string()
    };
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn parse_user_agent(
    ua: &str,
) -> (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    DeviceType,
    bool,
) {
    if ua.is_empty() || ua == "-" {
        return (None, None, None, None, DeviceType::Unknown, false);
    }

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
