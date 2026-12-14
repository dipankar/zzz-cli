use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

use crate::models::site::OutputFormat;

#[derive(Parser)]
#[command(name = "zzz")]
#[command(about = "Headless multi-site analytics CLI — GA4 for agents")]
#[command(version)]
pub struct Cli {
    /// Site alias to operate on (overrides default)
    #[arg(short, long, global = true)]
    pub site: Option<String>,

    /// Output format [default: table on a terminal, json when piped]
    #[arg(short, long, global = true, env = "ZZZ_FORMAT")]
    pub format: Option<OutputFormat>,

    /// Verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Start the analytics collector server (sidecar)
    Serve(ServeArgs),

    /// Manage registered sites
    Site(SiteArgs),

    /// Query analytics from collector
    Analytics(AnalyticsArgs),

    /// Real-time analytics
    Realtime,

    /// Google Search Console data
    Gsc(GscArgs),

    /// Bing Webmaster Tools data
    Bing(BingArgs),

    /// Combine analytics with webmaster data
    Combine(CombineArgs),

    /// Saved funnel management and sequential analysis
    Funnel(FunnelArgs),

    /// Content optimization insights (pre-built analytics for agents)
    Insights(InsightsArgs),

    /// Discover available dimensions, metrics, tables, and commands
    Schema(SchemaArgs),

    /// Sync analytics data from S3 to local storage
    Sync(SyncArgs),

    /// Ingest web server logs (nginx/Caddy/Apache) -- optional
    Ingest(IngestArgs),

    /// Data lifecycle management (compact, split, archive)
    Data(DataArgs),

    /// Local database operations
    Db(DbArgs),

    /// Export data
    Export(ExportArgs),
}

// === Serve ===

#[derive(Args)]
pub struct ServeArgs {
    /// Path to collector config file
    #[arg(short, long, default_value = "zzz.toml")]
    pub config: PathBuf,
}

// === Site ===

#[derive(Args)]
pub struct SiteArgs {
    #[command(subcommand)]
    pub command: SiteCommands,
}

#[derive(Subcommand)]
pub enum SiteCommands {
    /// Register a new site
    Add {
        alias: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        domain: String,
        #[arg(long)]
        collector_url: String,
        #[arg(long)]
        api_key: String,
        /// S3 bucket name (required)
        #[arg(long)]
        s3_bucket: String,
        /// S3 region
        #[arg(long, default_value = "us-east-1")]
        s3_region: String,
        /// S3 key prefix
        #[arg(long, default_value = "v1/")]
        s3_prefix: String,
        /// S3 endpoint (for R2/MinIO/DO Spaces)
        #[arg(long)]
        s3_endpoint: Option<String>,
    },
    /// Remove a registered site
    Remove { alias: String },
    /// List all registered sites
    List,
    /// Switch default site
    Switch { alias: String },
    /// Check site connectivity and auth status
    Status,
}

// === Analytics ===

#[derive(Args)]
pub struct AnalyticsArgs {
    #[command(subcommand)]
    pub command: AnalyticsCommands,
}

#[derive(Subcommand)]
pub enum AnalyticsCommands {
    /// Traffic overview
    Overview {
        #[arg(long, default_value = "30d")]
        range: String,
    },
    /// Top pages
    Pages {
        #[arg(long, default_value = "30d")]
        range: String,
        #[arg(long, default_value = "50")]
        limit: usize,
    },
    /// Top referrers
    Referrers {
        #[arg(long, default_value = "30d")]
        range: String,
    },
    /// Device breakdown
    Devices {
        #[arg(long, default_value = "30d")]
        range: String,
    },
    /// Country breakdown
    Countries {
        #[arg(long, default_value = "30d")]
        range: String,
    },
    /// Funnel analysis
    Funnel {
        /// Comma-separated page paths
        #[arg(long, value_delimiter = ',')]
        steps: Vec<String>,
        #[arg(long, default_value = "30d")]
        range: String,
    },
    /// Structured GA4-style query (JSON input)
    Query { json: String },
    /// Raw DuckDB SQL query
    Sql { sql: String },
    /// Pull analytics to local cache
    Pull {
        #[arg(long, default_value = "30d")]
        range: String,
    },
}

// === GSC ===

#[derive(Args)]
pub struct GscArgs {
    #[command(subcommand)]
    pub command: GscCommands,
}

#[derive(Subcommand)]
pub enum GscCommands {
    /// Authenticate with Google Search Console
    Auth {
        /// Manual mode (paste redirect URL instead of auto-callback)
        #[arg(long)]
        manual: bool,
    },
    /// GSC overview
    Overview {
        #[arg(long, default_value = "30d")]
        range: String,
    },
    /// Top pages by search performance
    Pages {
        #[arg(long, default_value = "30d")]
        range: String,
    },
    /// Top search queries
    Queries {
        #[arg(long, default_value = "30d")]
        range: String,
        #[arg(long, default_value = "100")]
        limit: usize,
    },
    /// Pull GSC data to local cache
    Pull {
        #[arg(long, default_value = "30d")]
        range: String,
    },
}

// === Bing ===

#[derive(Args)]
pub struct BingArgs {
    #[command(subcommand)]
    pub command: BingCommands,
}

#[derive(Subcommand)]
pub enum BingCommands {
    /// Bing overview
    Overview {
        #[arg(long, default_value = "30d")]
        range: String,
    },
    /// Top pages
    Pages {
        #[arg(long, default_value = "30d")]
        range: String,
    },
    /// Pull Bing data to local cache
    Pull {
        #[arg(long, default_value = "30d")]
        range: String,
    },
}

// === Combine ===

#[derive(Args)]
pub struct CombineArgs {
    #[command(subcommand)]
    pub command: CombineCommands,
}

#[derive(Subcommand)]
pub enum CombineCommands {
    /// Combined page-level data from all sources
    Pages {
        #[arg(long, default_value = "30d")]
        range: String,
    },
    /// Combined overview across all sources
    Overview {
        #[arg(long, default_value = "30d")]
        range: String,
    },
}

// === Data lifecycle ===

#[derive(Args)]
pub struct DataArgs {
    #[command(subcommand)]
    pub command: DataCommands,
}

#[derive(Subcommand)]
pub enum DataCommands {
    /// Show partition info and storage usage
    Status,
    /// Vacuum and optimize active database
    Compact,
    /// Split old data into time-bounded partitions
    Split {
        #[arg(long, default_value = "90")]
        before: u32,
    },
    /// Archive partition to S3-compatible object store
    Archive {
        #[arg(long)]
        partition: String,
    },
    /// Restore archived partition from S3
    Restore {
        #[arg(long)]
        partition: String,
    },
    /// Permanently delete a partition
    Delete {
        #[arg(long)]
        partition: String,
    },
    /// Erase all data for a given ip_hash or session_id (GDPR right to erasure)
    Erase {
        /// IP hash to erase
        #[arg(long)]
        ip_hash: Option<String>,
        /// Session ID to erase
        #[arg(long)]
        session_id: Option<String>,
        /// Skip confirmation prompt
        #[arg(long)]
        confirm: bool,
    },
}

// === DB ===

#[derive(Args)]
pub struct DbArgs {
    #[command(subcommand)]
    pub command: DbCommands,
}

#[derive(Subcommand)]
pub enum DbCommands {
    /// Show local cache stats
    Stats,
    /// Compact local database
    Compact,
    /// Clear cached data
    Clear {
        #[arg(long)]
        source: Option<String>,
    },
}

// === Funnel ===

#[derive(Args)]
pub struct FunnelArgs {
    #[command(subcommand)]
    pub command: FunnelCommands,
}

#[derive(Subcommand)]
pub enum FunnelCommands {
    /// Create a saved funnel
    Create {
        /// Funnel name (slug)
        name: String,
        /// Comma-separated page paths
        #[arg(long, value_delimiter = ',')]
        steps: Vec<String>,
    },
    /// List saved funnels
    List,
    /// Run a saved funnel with sequential analysis
    Run {
        /// Funnel name
        name: String,
        #[arg(long, default_value = "30d")]
        range: String,
    },
    /// Delete a saved funnel
    Delete {
        /// Funnel name
        name: String,
    },
}

// === Insights ===

#[derive(Args)]
pub struct InsightsArgs {
    #[command(subcommand)]
    pub command: InsightsCommands,
}

#[derive(Subcommand)]
pub enum InsightsCommands {
    /// Top performing content ranked by composite score
    TopContent {
        #[arg(long, default_value = "30d")]
        range: String,
        #[arg(long, default_value = "20")]
        limit: usize,
        /// Compare with previous period
        #[arg(long)]
        compare: bool,
    },
    /// High-traffic pages with low engagement
    Underperforming {
        #[arg(long, default_value = "30d")]
        range: String,
        #[arg(long, default_value = "20")]
        limit: usize,
    },
    /// Content with biggest growth vs previous period
    Trending {
        #[arg(long, default_value = "7d")]
        range: String,
        #[arg(long, default_value = "20")]
        limit: usize,
    },
    /// Content with biggest decline vs previous period
    Declining {
        #[arg(long, default_value = "7d")]
        range: String,
        #[arg(long, default_value = "20")]
        limit: usize,
    },
    /// Engagement analysis per page (time, scroll, clicks)
    Engagement {
        #[arg(long, default_value = "30d")]
        range: String,
        #[arg(long, default_value = "20")]
        limit: usize,
        /// Filter to specific page path
        #[arg(long)]
        path: Option<String>,
    },
    /// Traffic sources ranked by engagement quality
    Sources {
        #[arg(long, default_value = "30d")]
        range: String,
        #[arg(long, default_value = "20")]
        limit: usize,
    },
    /// Pages that lead to form submissions
    Conversions {
        #[arg(long, default_value = "30d")]
        range: String,
        #[arg(long, default_value = "20")]
        limit: usize,
    },
    /// Crawler activity correlated with content performance
    CrawlHealth {
        #[arg(long, default_value = "30d")]
        range: String,
        #[arg(long, default_value = "20")]
        limit: usize,
    },
    /// Compare two arbitrary periods side-by-side
    Compare {
        /// Current period (e.g. "7d", "30d", "2026-03-01..2026-03-31")
        #[arg(long)]
        current: String,
        /// Previous period
        #[arg(long)]
        previous: String,
        #[arg(long, default_value = "20")]
        limit: usize,
    },
}

// === Schema ===

#[derive(Args)]
pub struct SchemaArgs {
    #[command(subcommand)]
    pub command: SchemaCommands,
}

#[derive(Subcommand)]
pub enum SchemaCommands {
    /// List available dimensions for grouping
    Dimensions,
    /// List available metrics
    Metrics,
    /// List available filter operators
    Filters,
    /// Describe database tables and columns
    Tables,
    /// List all CLI commands an agent can call
    Commands,
}

// === Sync ===

#[derive(Args)]
pub struct SyncArgs {
    /// Force full re-sync (ignore local state)
    #[arg(long)]
    pub force: bool,
}

// === Ingest ===

#[derive(Args)]
pub struct IngestArgs {
    /// Path to log file
    pub logfile: PathBuf,

    /// Log format
    #[arg(long, default_value = "auto")]
    pub log_format: crate::ingest::parser::LogFormat,

    /// Site ID to tag ingested data with
    #[arg(long)]
    pub site_id: String,

    /// Watch file for new lines (tail mode)
    #[arg(long)]
    pub watch: bool,

    /// Path to collector config (for DB location)
    #[arg(short, long, default_value = "zzz.toml")]
    pub config: PathBuf,
}

// === Export ===

#[derive(Args)]
pub struct ExportArgs {
    /// Data source to export
    #[arg(long)]
    pub source: Option<String>,

    /// Export format (overrides global --format)
    #[arg(long, default_value = "json")]
    pub export_format: String,

    /// Output file path
    #[arg(short, long)]
    pub output: Option<String>,
}
