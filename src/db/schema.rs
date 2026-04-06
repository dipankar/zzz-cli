/// DuckDB schema migrations for the analytics collector
pub const SCHEMA: &str = r#"
-- Server request logs (multi-site)
CREATE TABLE IF NOT EXISTS request_logs (
    id UUID PRIMARY KEY,
    site_id VARCHAR NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL,
    method VARCHAR,
    path VARCHAR NOT NULL,
    query_string VARCHAR,
    ip_hash VARCHAR NOT NULL,
    user_agent VARCHAR,
    browser VARCHAR,
    browser_version VARCHAR,
    os VARCHAR,
    os_version VARCHAR,
    device_type VARCHAR,
    is_bot BOOLEAN,
    referrer VARCHAR,
    referrer_domain VARCHAR,
    utm_source VARCHAR,
    utm_medium VARCHAR,
    utm_campaign VARCHAR,
    utm_term VARCHAR,
    utm_content VARCHAR,
    country_code VARCHAR,
    city VARCHAR,
    status_code SMALLINT,
    response_time_ms INTEGER,
    response_size_bytes BIGINT,
    source VARCHAR DEFAULT 'collector'
);

-- Materialized sessions (derived from request_logs)
CREATE TABLE IF NOT EXISTS sessions (
    session_id VARCHAR NOT NULL,
    site_id VARCHAR NOT NULL,
    first_seen TIMESTAMPTZ NOT NULL,
    last_seen TIMESTAMPTZ NOT NULL,
    page_count INTEGER,
    entry_page VARCHAR,
    exit_page VARCHAR,
    device_type VARCHAR,
    browser VARCHAR,
    os VARCHAR,
    country_code VARCHAR,
    referrer_domain VARCHAR,
    utm_source VARCHAR,
    utm_medium VARCHAR,
    utm_campaign VARCHAR,
    duration_seconds INTEGER,
    is_bounce BOOLEAN
);

-- Client-side engagement events
CREATE TABLE IF NOT EXISTS engagement_events (
    id UUID PRIMARY KEY,
    site_id VARCHAR NOT NULL,
    session_id VARCHAR NOT NULL,
    page_path VARCHAR NOT NULL,
    event_type VARCHAR NOT NULL,
    event_data JSON,
    timestamp TIMESTAMPTZ NOT NULL
);

-- Form submissions
CREATE TABLE IF NOT EXISTS form_submissions (
    id UUID PRIMARY KEY,
    site_id VARCHAR NOT NULL,
    form_id VARCHAR NOT NULL,
    session_id VARCHAR,
    page_path VARCHAR,
    form_data JSON NOT NULL,
    ip_hash VARCHAR,
    timestamp TIMESTAMPTZ NOT NULL
);

-- Data lifecycle tracking
CREATE TABLE IF NOT EXISTS data_partitions (
    partition_id VARCHAR PRIMARY KEY,
    site_id VARCHAR NOT NULL,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    row_count BIGINT,
    size_bytes BIGINT,
    status VARCHAR NOT NULL DEFAULT 'active',
    archived_at TIMESTAMPTZ,
    archive_path VARCHAR,
    created_at TIMESTAMPTZ NOT NULL
);

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_req_site_ts ON request_logs(site_id, timestamp);
CREATE INDEX IF NOT EXISTS idx_req_path ON request_logs(site_id, path);
CREATE INDEX IF NOT EXISTS idx_req_status ON request_logs(status_code);
CREATE INDEX IF NOT EXISTS idx_sessions_site ON sessions(site_id, first_seen);
CREATE INDEX IF NOT EXISTS idx_eng_site_ts ON engagement_events(site_id, timestamp);
CREATE INDEX IF NOT EXISTS idx_eng_session ON engagement_events(session_id);
CREATE INDEX IF NOT EXISTS idx_eng_path ON engagement_events(page_path);
CREATE INDEX IF NOT EXISTS idx_form_site ON form_submissions(site_id, timestamp);
CREATE INDEX IF NOT EXISTS idx_form_id ON form_submissions(form_id);
CREATE INDEX IF NOT EXISTS idx_partitions_site ON data_partitions(site_id, status);
CREATE INDEX IF NOT EXISTS idx_req_source ON request_logs(source);
CREATE INDEX IF NOT EXISTS idx_req_bot ON request_logs(is_bot);

-- Convenience view for crawler/bot traffic
CREATE VIEW IF NOT EXISTS crawler_logs AS
SELECT * FROM request_logs WHERE is_bot = true;
"#;
