use chrono::{DateTime, Utc};
use regex::Regex;
use uuid::Uuid;

use crate::geoip::GeoIpLookup;
use crate::models::analytics::{DeviceType, RequestLog};
use crate::privacy::IpHasher;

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
pub fn parse_line(
    line: &str,
    format: LogFormat,
    site_id: &str,
    geoip: Option<&GeoIpLookup>,
    hasher: &IpHasher,
) -> Option<RequestLog> {
    match format {
        LogFormat::Auto => parse_json_line(line, site_id, geoip, hasher)
            .or_else(|| parse_combined_line(line, site_id, geoip, hasher)),
        LogFormat::Combined => parse_combined_line(line, site_id, geoip, hasher),
        LogFormat::Json => parse_json_line(line, site_id, geoip, hasher),
    }
}

fn parse_combined_line(
    line: &str,
    site_id: &str,
    geoip: Option<&GeoIpLookup>,
    hasher: &IpHasher,
) -> Option<RequestLog> {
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
        .map(|g| {
            let r = g.lookup(ip);
            (r.country_code, r.city)
        })
        .unwrap_or((None, None));

    let ip_hash = hasher.hash(ip);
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

fn parse_json_line(
    line: &str,
    site_id: &str,
    geoip: Option<&GeoIpLookup>,
    hasher: &IpHasher,
) -> Option<RequestLog> {
    let v: serde_json::Value = serde_json::from_str(line).ok()?;
    let obj = v.as_object()?;

    let request = &v["request"];
    let header = |name: &str| request["headers"][name][0].as_str();
    let ip = request["remote_ip"]
        .as_str()
        .or_else(|| request["client_ip"].as_str())
        .or_else(|| v["remote_ip"].as_str())
        .or_else(|| v["remote_addr"].as_str())
        .unwrap_or("unknown");

    let timestamp = ["time", "ts", "timestamp"].into_iter().find_map(|key| {
        let value = obj.get(key)?;
        if let Some(s) = value.as_str() {
            return DateTime::parse_from_rfc3339(s).ok().map(|d| d.to_utc());
        }
        // Caddy records fractional Unix seconds. DuckDB timestamps use microseconds.
        DateTime::from_timestamp_micros((value.as_f64()? * 1_000_000.0).round() as i64)
    })?;

    let method = request["method"]
        .as_str()
        .or_else(|| v["method"].as_str())
        .unwrap_or("GET");
    let uri = request["uri"]
        .as_str()
        .or_else(|| v["uri"].as_str())
        .or_else(|| v["path"].as_str())
        .or_else(|| v["request_uri"].as_str())
        .unwrap_or("/");
    let (path, query_string) = uri
        .split_once('?')
        .map_or((uri, None), |(path, query)| (path, Some(query.to_string())));
    let status = obj.get("status").and_then(|v| v.as_u64()).unwrap_or(200) as u16;
    let size = obj
        .get("size")
        .or_else(|| obj.get("body_bytes_sent"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let user_agent = header("User-Agent")
        .or_else(|| v["user_agent"].as_str())
        .or_else(|| v["http_user_agent"].as_str())
        .unwrap_or("");
    let referrer = header("Referer")
        .or_else(|| v["referer"].as_str())
        .or_else(|| v["http_referer"].as_str());
    let duration_s = obj.get("duration").and_then(|v| v.as_f64()).unwrap_or(0.0);

    // GeoIP lookup before hashing
    let (country_code, city) = geoip
        .map(|g| {
            let r = g.lookup(ip);
            (r.country_code, r.city)
        })
        .unwrap_or((None, None));

    let ip_hash = hasher.hash(ip);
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
        query_string,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caddy_request_fields_and_header_arrays() {
        let hasher = IpHasher::new(b"test".to_vec(), false);
        let line = r#"{
            "ts": 1700000000.125, "status": 201, "size": 42,
            "request": {
                "remote_ip": "192.0.2.10", "client_ip": "192.0.2.11",
                "method": "POST", "uri": "/submit?next=/a?b",
                "headers": {
                    "User-Agent": ["Example/1", "second"],
                    "Referer": ["https://example.org/start", "https://example.org/other"]
                }
            }
        }"#;

        let log = parse_line(line, LogFormat::Json, "site", None, &hasher).unwrap();
        assert_eq!(log.ip_hash, hasher.hash("192.0.2.10"));
        assert_eq!(log.method, "POST");
        assert_eq!(log.path, "/submit");
        assert_eq!(log.query_string.as_deref(), Some("next=/a?b"));
        assert_eq!(log.user_agent.as_deref(), Some("Example/1"));
        assert_eq!(log.referrer.as_deref(), Some("https://example.org/start"));
        assert_eq!(log.status_code, 201);
        assert_eq!(log.response_size_bytes, 42);
        assert_eq!(log.timestamp.timestamp_millis(), 1_700_000_000_125);
    }

    #[test]
    fn caddy_client_ip_and_optional_headers() {
        let hasher = IpHasher::new(b"test".to_vec(), false);
        let line = r#"{"ts":1700000000,"request":{"client_ip":"192.0.2.11","uri":"/info","headers":{"Referer":[]}}}"#;
        let log = parse_line(line, LogFormat::Auto, "site", None, &hasher).unwrap();
        assert_eq!(log.ip_hash, hasher.hash("192.0.2.11"));
        assert_eq!(log.path, "/info");
        assert_eq!(log.query_string, None);
        assert_eq!(log.referrer, None);
    }

    #[test]
    fn flat_nginx_with_request_string() {
        let hasher = IpHasher::new(b"test".to_vec(), false);
        let line = r#"{
            "time":"2026-04-05T11:15:30+01:00", "remote_addr":"203.0.113.42",
            "request":"HEAD /blog?p=1 HTTP/1.1", "method":"HEAD", "request_uri":"/blog?p=1",
            "http_user_agent":"Example/2", "http_referer":"https://example.net/",
            "status":304, "body_bytes_sent":123
        }"#;

        let log = parse_line(line, LogFormat::Json, "site", None, &hasher).unwrap();
        assert_eq!(log.ip_hash, hasher.hash("203.0.113.42"));
        assert_eq!(log.method, "HEAD");
        assert_eq!(log.path, "/blog");
        assert_eq!(log.query_string.as_deref(), Some("p=1"));
        assert_eq!(log.user_agent.as_deref(), Some("Example/2"));
        assert_eq!(log.referrer.as_deref(), Some("https://example.net/"));
        assert_eq!(log.status_code, 304);
        assert_eq!(log.response_size_bytes, 123);
        assert_eq!(log.timestamp.to_rfc3339(), "2026-04-05T10:15:30+00:00");
    }

    #[test]
    fn json_needs_a_recognisable_timestamp() {
        let hasher = IpHasher::new(b"test".to_vec(), false);
        for line in [r#"{}"#, r#"{"ts":null}"#, r#"{"timestamp":"bad"}"#] {
            assert!(parse_line(line, LogFormat::Json, "site", None, &hasher).is_none());
        }
        let line = r#"{"time":"bad","ts":0}"#;
        let log = parse_line(line, LogFormat::Auto, "site", None, &hasher).unwrap();
        assert_eq!(log.timestamp.timestamp(), 0);
    }
}
