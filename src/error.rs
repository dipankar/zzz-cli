use thiserror::Error;

#[derive(Error, Debug)]
pub enum ZzzError {
    #[error("Database error: {0}")]
    Database(#[from] duckdb::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Config error: {0}")]
    Config(String),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Unauthorized")]
    Unauthorized,

    /// Credentials missing or rejected (exit code 3)
    #[error("Authentication error: {0}")]
    Auth(String),

    /// Invalid arguments or combination of arguments (exit code 2)
    #[error("{0}")]
    Usage(String),

    /// Upstream asked us to slow down (exit code 5)
    #[error("Rate limited: {0}")]
    RateLimited(String),

    /// Connection failure or timeout (exit code 6)
    #[error("Network error: {0}")]
    Network(String),

    /// Command exists but is not implemented yet (exit code 1)
    #[error("Not implemented: {0}")]
    NotImplemented(String),

    #[error("Query error: {0}")]
    Query(String),

    #[error("Lifecycle error: {0}")]
    Lifecycle(String),

    #[error("S3 error: {0}")]
    S3(String),

    #[error("Sync error: {0}")]
    Sync(String),

    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, ZzzError>;

/// Process exit codes (documented in docs/cli/output-formats.md).
pub mod exit {
    pub const OK: u8 = 0;
    pub const GENERAL: u8 = 1;
    pub const USAGE: u8 = 2;
    pub const AUTH_CONFIG: u8 = 3;
    pub const NOT_FOUND: u8 = 4;
    pub const RATE_LIMITED: u8 = 5;
    pub const NETWORK: u8 = 6;
}

/// Machine-readable classification of a CLI error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorInfo {
    pub exit_code: u8,
    pub code: &'static str,
    pub hint: Option<&'static str>,
}

fn info(exit_code: u8, code: &'static str, hint: Option<&'static str>) -> ErrorInfo {
    ErrorInfo {
        exit_code,
        code,
        hint,
    }
}

fn classify_status(status: u16) -> Option<ErrorInfo> {
    Some(match status {
        401 | 403 => info(
            exit::AUTH_CONFIG,
            "auth",
            Some("Check the site's api_key (`zzz site add ... --api-key`)."),
        ),
        404 => info(exit::NOT_FOUND, "not_found", None),
        429 => info(exit::RATE_LIMITED, "rate_limited", Some("Retry later.")),
        400 | 422 => info(exit::GENERAL, "bad_request", None),
        _ => return None,
    })
}

fn classify_reqwest(e: &reqwest::Error) -> ErrorInfo {
    if e.is_timeout() || e.is_connect() {
        return info(
            exit::NETWORK,
            "network",
            Some("Is the collector running and reachable at collector_url?"),
        );
    }
    if let Some(i) = e.status().and_then(|s| classify_status(s.as_u16())) {
        return i;
    }
    if e.is_request() {
        return info(exit::NETWORK, "network", None);
    }
    info(exit::GENERAL, "http", None)
}

/// Map any error to an exit code and a stable error code.
pub fn classify(err: &anyhow::Error) -> ErrorInfo {
    for cause in err.chain() {
        if let Some(z) = cause.downcast_ref::<ZzzError>() {
            return match z {
                ZzzError::Usage(_) => {
                    info(exit::USAGE, "usage", Some("Run with --help for usage."))
                }
                ZzzError::Config(_) => info(exit::AUTH_CONFIG, "config", None),
                ZzzError::Unauthorized | ZzzError::Auth(_) => info(
                    exit::AUTH_CONFIG,
                    "auth",
                    Some("Check API keys / S3 credentials."),
                ),
                ZzzError::NotFound(_) => info(exit::NOT_FOUND, "not_found", None),
                ZzzError::RateLimited(_) => {
                    info(exit::RATE_LIMITED, "rate_limited", Some("Retry later."))
                }
                ZzzError::Network(_) => info(
                    exit::NETWORK,
                    "network",
                    Some("Check connectivity and endpoint URLs."),
                ),
                ZzzError::Http(e) => classify_reqwest(e),
                ZzzError::NotImplemented(_) => info(exit::GENERAL, "not_implemented", None),
                ZzzError::Database(_) => info(exit::GENERAL, "database", None),
                ZzzError::Io(_) => info(exit::GENERAL, "io", None),
                ZzzError::Json(_) => info(exit::GENERAL, "json", None),
                ZzzError::Query(_) => info(exit::GENERAL, "query", None),
                ZzzError::S3(_) => info(exit::GENERAL, "s3", None),
                ZzzError::Sync(_) => info(exit::GENERAL, "sync", None),
                ZzzError::Lifecycle(_) | ZzzError::Other(_) => info(exit::GENERAL, "error", None),
            };
        }
        if let Some(e) = cause.downcast_ref::<reqwest::Error>() {
            return classify_reqwest(e);
        }
    }
    info(exit::GENERAL, "error", None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(e: ZzzError) -> ErrorInfo {
        classify(&anyhow::Error::from(e))
    }

    #[test]
    fn exit_codes() {
        assert_eq!(c(ZzzError::Usage("x".into())).exit_code, 2);
        assert_eq!(c(ZzzError::Config("x".into())).exit_code, 3);
        assert_eq!(c(ZzzError::Auth("x".into())).exit_code, 3);
        assert_eq!(c(ZzzError::Unauthorized).exit_code, 3);
        assert_eq!(c(ZzzError::NotFound("x".into())).exit_code, 4);
        assert_eq!(c(ZzzError::RateLimited("x".into())).exit_code, 5);
        assert_eq!(c(ZzzError::Network("x".into())).exit_code, 6);
        assert_eq!(
            c(ZzzError::NotImplemented("x".into())).code,
            "not_implemented"
        );
        assert_eq!(c(ZzzError::S3("x".into())).exit_code, 1);
        assert_eq!(classify(&anyhow::anyhow!("plain")).exit_code, 1);
    }

    #[test]
    fn wrapped_errors_are_found_in_the_chain() {
        let e = anyhow::Error::from(ZzzError::NotFound("site".into())).context("loading");
        assert_eq!(classify(&e).exit_code, 4);
    }

    #[test]
    fn http_statuses() {
        assert_eq!(classify_status(401).unwrap().exit_code, 3);
        assert_eq!(classify_status(403).unwrap().exit_code, 3);
        assert_eq!(classify_status(404).unwrap().exit_code, 4);
        assert_eq!(classify_status(429).unwrap().exit_code, 5);
        assert!(classify_status(500).is_none());
    }
}
