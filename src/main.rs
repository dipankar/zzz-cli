#![allow(dead_code)]

use std::io::IsTerminal;
use std::process::ExitCode;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod app;
mod auth;
mod client;
mod commands;
mod config;
mod db;
mod error;
mod geoip;
mod ingest;
mod lifecycle;
mod models;
mod output;
mod privacy;
mod query;
mod server;
mod storage;

use app::*;
use models::site::OutputFormat;

fn main() -> ExitCode {
    let cli = Cli::parse(); // usage errors: clap prints them and exits with 2
    let is_serve = matches!(cli.command, Commands::Serve(_));

    // Logs always go to stderr so stdout carries only command output.
    let default_level = if cli.verbose {
        "debug"
    } else if is_serve {
        "info"
    } else {
        "warn"
    };
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| default_level.into()),
        )
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
        .init();

    let format = resolve_format(cli.format);
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => return report_error(&anyhow::Error::from(e), format),
    };
    match runtime.block_on(run(cli, format)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => report_error(&e, format),
    }
}

/// `--format`/`ZZZ_FORMAT` > `settings.output_format` in ~/.zzz/config.toml >
/// table on a terminal, JSON otherwise.
fn resolve_format(flag: Option<OutputFormat>) -> OutputFormat {
    flag.or_else(|| {
        config::load_cli_config()
            .ok()
            .and_then(|c| c.settings.output_format)
    })
    .unwrap_or_else(|| {
        if std::io::stdout().is_terminal() {
            OutputFormat::Table
        } else {
            OutputFormat::Json
        }
    })
}

/// Print the error on stderr (one JSON object in JSON mode) and return the
/// documented exit code.
fn report_error(err: &anyhow::Error, format: OutputFormat) -> ExitCode {
    let info = error::classify(err);
    if format == OutputFormat::Json {
        let mut body = serde_json::json!({ "code": info.code, "message": format!("{err:#}") });
        if let Some(hint) = info.hint {
            body["hint"] = hint.into();
        }
        eprintln!("{}", serde_json::json!({ "error": body }));
    } else {
        eprintln!("error: {err:#}");
        if let Some(hint) = info.hint {
            eprintln!("hint: {hint}");
        }
    }
    ExitCode::from(info.exit_code)
}

async fn run(cli: Cli, format: OutputFormat) -> Result<()> {
    let site = cli.site.as_deref();

    match cli.command {
        Commands::Serve(args) => commands::serve::run(args.config).await,

        Commands::Site(args) => match args.command {
            SiteCommands::Add {
                alias,
                name,
                domain,
                collector_url,
                api_key,
                s3_bucket,
                s3_region,
                s3_prefix,
                s3_endpoint,
            } => {
                commands::site::add(
                    &alias,
                    &name,
                    &domain,
                    &collector_url,
                    &api_key,
                    &s3_bucket,
                    &s3_region,
                    &s3_prefix,
                    s3_endpoint.as_deref(),
                )
                .await
            }
            SiteCommands::Remove { alias } => commands::site::remove(&alias).await,
            SiteCommands::List => commands::site::list(format).await,
            SiteCommands::Switch { alias } => commands::site::switch(&alias).await,
            SiteCommands::Status => commands::site::status(site, format).await,
        },

        Commands::Analytics(args) => match args.command {
            AnalyticsCommands::Overview { range } => {
                commands::analytics::overview(site, &range, format).await
            }
            AnalyticsCommands::Pages { range, limit } => {
                commands::analytics::pages(site, &range, limit, format).await
            }
            AnalyticsCommands::Referrers { range } => {
                commands::analytics::referrers(site, &range, format).await
            }
            AnalyticsCommands::Devices { range } => {
                commands::analytics::devices(site, &range, format).await
            }
            AnalyticsCommands::Countries { range } => {
                commands::analytics::countries(site, &range, format).await
            }
            AnalyticsCommands::Funnel { steps, range } => {
                commands::analytics::funnel(site, &steps, &range, format).await
            }
            AnalyticsCommands::Query { json } => {
                commands::analytics::query(site, &json, format).await
            }
            AnalyticsCommands::Sql { sql } => commands::analytics::sql(site, &sql, format).await,
            AnalyticsCommands::Pull { range: _ } => {
                crate::commands::not_implemented("Analytics pull")
            }
        },

        Commands::Realtime => commands::realtime::run(site, format).await,

        Commands::Gsc(args) => match args.command {
            GscCommands::Auth { manual } => commands::gsc::auth(site, manual).await,
            GscCommands::Overview { range } => commands::gsc::overview(site, &range, format).await,
            GscCommands::Pages { range } => commands::gsc::pages(site, &range, format).await,
            GscCommands::Queries { range, limit } => {
                commands::gsc::queries(site, &range, limit, format).await
            }
            GscCommands::Pull { range } => commands::gsc::pull(site, &range).await,
        },

        Commands::Bing(args) => match args.command {
            BingCommands::Overview { range } => {
                commands::bing::overview(site, &range, format).await
            }
            BingCommands::Pages { range } => commands::bing::pages(site, &range, format).await,
            BingCommands::Pull { range } => commands::bing::pull(site, &range).await,
        },

        Commands::Combine(args) => match args.command {
            CombineCommands::Pages { range } => {
                commands::combine::pages(site, &range, format).await
            }
            CombineCommands::Overview { range } => {
                commands::combine::overview(site, &range, format).await
            }
        },

        Commands::Funnel(args) => match args.command {
            FunnelCommands::Create { name, steps } => {
                commands::funnel::create(&name, &steps, site).await
            }
            FunnelCommands::List => commands::funnel::list(site, format).await,
            FunnelCommands::Run { name, range } => {
                commands::funnel::run(&name, &range, site, format).await
            }
            FunnelCommands::Delete { name } => commands::funnel::delete(&name, site).await,
        },

        Commands::Insights(args) => match args.command {
            InsightsCommands::TopContent {
                range,
                limit,
                compare,
            } => commands::insights::top_content(site, &range, limit, compare, format).await,
            InsightsCommands::Underperforming { range, limit } => {
                commands::insights::underperforming(site, &range, limit, format).await
            }
            InsightsCommands::Trending { range, limit } => {
                commands::insights::trending(site, &range, limit, format).await
            }
            InsightsCommands::Declining { range, limit } => {
                commands::insights::declining(site, &range, limit, format).await
            }
            InsightsCommands::Engagement { range, limit, path } => {
                commands::insights::engagement(site, &range, limit, path.as_deref(), format).await
            }
            InsightsCommands::Sources { range, limit } => {
                commands::insights::sources(site, &range, limit, format).await
            }
            InsightsCommands::Conversions { range, limit } => {
                commands::insights::conversions(site, &range, limit, format).await
            }
            InsightsCommands::CrawlHealth { range, limit } => {
                commands::insights::crawl_health(site, &range, limit, format).await
            }
            InsightsCommands::Compare {
                current,
                previous,
                limit,
            } => commands::insights::compare(site, &current, &previous, limit, format).await,
        },

        Commands::Schema(args) => match args.command {
            SchemaCommands::Dimensions => commands::schema::dimensions(site, format).await,
            SchemaCommands::Metrics => commands::schema::metrics(site, format).await,
            SchemaCommands::Filters => commands::schema::filters(format).await,
            SchemaCommands::Tables => commands::schema::tables(site, format).await,
            SchemaCommands::Commands => commands::schema::commands(format).await,
        },

        Commands::Sync(args) => commands::sync::run(site, format, args.force).await,

        Commands::Ingest(args) => {
            if args.watch {
                commands::ingest::watch(&args.logfile, args.log_format, &args.site_id, &args.config)
                    .await
            } else {
                commands::ingest::run(&args.logfile, args.log_format, &args.site_id, &args.config)
                    .await
            }
        }

        Commands::Data(args) => match args.command {
            DataCommands::Status => commands::data::status(site, format).await,
            DataCommands::Compact => commands::data::compact(site, format).await,
            DataCommands::Split { before } => commands::data::split(site, before).await,
            DataCommands::Archive { partition } => commands::data::archive(site, &partition).await,
            DataCommands::Restore { partition } => commands::data::restore(site, &partition).await,
            DataCommands::Delete { partition } => commands::data::delete(site, &partition).await,
            DataCommands::Erase {
                ip_hash,
                session_id,
                confirm,
            } => {
                commands::data::erase(
                    site,
                    ip_hash.as_deref(),
                    session_id.as_deref(),
                    confirm,
                    format,
                )
                .await
            }
        },

        Commands::Db(args) => match args.command {
            DbCommands::Stats => commands::db::stats(format).await,
            DbCommands::Compact => commands::db::compact().await,
            DbCommands::Clear { source } => commands::db::clear(source.as_deref()).await,
        },

        Commands::Export(args) => {
            commands::export::run(site, args.source.as_deref(), format, args.output.as_deref())
                .await
        }
    }
}
