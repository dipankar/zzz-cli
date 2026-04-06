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
