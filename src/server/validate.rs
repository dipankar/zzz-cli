//! Input validation for the public ingestion endpoints.
//!
//! The collector accepts unauthenticated writes from browsers, so every
//! field is bounded. `site_id` is especially important: it becomes part of
//! the S3 key prefix, so it must never contain `/` or other characters that
//! could address another site's data.

/// Maximum accepted request body for ingestion endpoints.
pub const MAX_INGEST_BODY_BYTES: usize = 64 * 1024;
pub const MAX_SITE_ID_LEN: usize = 253;
pub const MAX_SESSION_ID_LEN: usize = 128;
pub const MAX_PATH_LEN: usize = 2048;
pub const MAX_FORM_ID_LEN: usize = 128;
pub const MAX_HEADER_VALUE_LEN: usize = 2048;
pub const MAX_EVENT_DATA_BYTES: usize = 8 * 1024;
pub const MAX_FORM_DATA_BYTES: usize = 32 * 1024;

/// A site ID is a hostname-like token: letters, digits and `.-_:[]`,
/// 1..=253 chars, not `.`/`..`.
pub fn is_valid_site_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_SITE_ID_LEN
        && s != "."
        && s != ".."
        && s.bytes().all(|b| {
            b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b':' | b'[' | b']')
        })
}

/// Session IDs are opaque tokens (analytics.js uses UUIDs).
pub fn is_valid_session_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= MAX_SESSION_ID_LEN && s.bytes().all(|b| b.is_ascii_graphic())
}

/// Page paths must be non-empty, bounded and free of control characters.
pub fn is_valid_page_path(s: &str) -> bool {
    !s.is_empty() && s.len() <= MAX_PATH_LEN && !s.chars().any(char::is_control)
}

/// Form IDs: letters, digits and `.-_`.
pub fn is_valid_form_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_FORM_ID_LEN
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

/// Truncate free-text values (user agent, referrer) to a sane bound on a
/// UTF-8 character boundary.
pub fn truncate(s: String, max: usize) -> String {
    if s.len() <= max {
        return s;
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_string()
}

/// Derive a safe site ID from a header value (Origin URL or Host).
/// Returns `None` if nothing usable can be extracted.
pub fn site_id_from_header(value: &str) -> Option<String> {
    let host = url::Url::parse(value)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_string()))
        .unwrap_or_else(|| value.to_string());
    let host = host.to_ascii_lowercase();
    if is_valid_site_id(&host) {
        Some(host)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_ids() {
        for ok in [
            "example.com",
            "blog.example.co.uk",
            "localhost",
            "localhost:3001",
            "[::1]",
            "my_site-1",
        ] {
            assert!(is_valid_site_id(ok), "{ok}");
        }
        for bad in [
            "",
            ".",
            "..",
            "a/b",
            "../x",
            "victim.com/data",
            "a b",
            "a\nb",
            &"x".repeat(254),
        ] {
            assert!(!is_valid_site_id(bad), "{bad:?}");
        }
    }

    #[test]
    fn session_ids() {
        assert!(is_valid_session_id("0b6f9d1e-3c4a-4b9e-9a51-1f2d3c4b5a69"));
        assert!(!is_valid_session_id(""));
        assert!(!is_valid_session_id("has space"));
        assert!(!is_valid_session_id(&"x".repeat(129)));
    }

    #[test]
    fn page_paths() {
        assert!(is_valid_page_path("/blog/post?x=1"));
        assert!(!is_valid_page_path(""));
        assert!(!is_valid_page_path("/a\u{0}b"));
        assert!(!is_valid_page_path(&"/".repeat(2049)));
    }

    #[test]
    fn form_ids() {
        assert!(is_valid_form_id("contact-form_1"));
        assert!(!is_valid_form_id("../etc"));
        assert!(!is_valid_form_id(""));
    }

    #[test]
    fn truncate_respects_char_boundaries() {
        assert_eq!(truncate("héllo".into(), 2), "h");
        assert_eq!(truncate("abc".into(), 10), "abc");
    }

    #[test]
    fn site_id_from_headers() {
        assert_eq!(
            site_id_from_header("https://Example.com").as_deref(),
            Some("example.com")
        );
        assert_eq!(
            site_id_from_header("localhost:3001").as_deref(),
            Some("localhost:3001")
        );
        assert_eq!(site_id_from_header("evil.com/../../x"), None);
    }
}
