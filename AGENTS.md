# AGENTS.md

Guidance for coding agents (and people) working in this repository. Read [CONTRIBUTING.md](https://github.com/dipankar/.github/blob/main/CONTRIBUTING.md) for the pull request flow.

## Commands

There is no CI workflow yet (see the board for the issue that adds one). Before opening a pull request, run:

```sh
cargo build --locked
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
```

The MSRV is `rust-version` in `Cargo.toml`. `duckdb` uses the `bundled` feature, so the first build compiles DuckDB from source (a C/C++ compiler is needed) and takes several minutes. Later builds are incremental. Run the CLI with `cargo run -- <args>`; the binary is `zzz`. The crate is not published to crates.io (`publish = false`).

## Layout

A single binary crate (edition 2024).

- `src/main.rs`: entry point, output-format resolution, error reporting; `src/app.rs`: clap definitions for every command
- `src/commands/`: one module per command (`analytics`, `insights`, `funnel`, `sync`, `ingest`, `data`, `db`, `site`, `serve`, `schema`, and the not-yet-implemented `gsc`, `bing`, `combine`, `export`)
- `src/server/`: the collector (`zzz serve`): axum app, routes, auth/CORS/logging middleware, request validation
- `src/lifecycle/`: collector buffering, spooling to Parquet, upload, compaction, scheduling
- `src/storage/`: S3 client and per-site `manifest.json` handling
- `src/db/`: DuckDB connection, schema, analytics repository, structured query engine
- `src/client/`: HTTP client for remote collectors (`collector.rs`) and stubs for Search Console and Bing
- `src/ingest/`: access-log parser for `zzz ingest`
- `src/models/`: shared data types; `src/privacy.rs`: IP hashing; `src/geoip.rs`: optional MaxMind lookup
- `src/error.rs`: error classification and exit codes; `src/output.rs`: table, JSON and CSV rendering
- `analytics.js`: the browser tracking snippet served by the collector
- `zzz.toml`: example collector configuration
- `documentation/`: MkDocs site (`mkdocs.yml`, `docs/`)

## Conventions

zzz follows the shared contract of the agent CLIs:

- Output: `--format table|json|csv` (or `ZZZ_FORMAT`). The default is a table on a terminal and JSON when stdout is piped.
- Errors: in JSON mode, one object on stderr, `{"error": {"code", "message", "hint"}}`. Otherwise plain `error:` / `hint:` lines on stderr.
- Exit codes (`src/error.rs`, documented in `documentation/docs/cli/output-formats.md`): `0` ok, `1` general, `2` usage, `3` auth or config, `4` not found, `5` rate limited, `6` network.
- Gaps: argument-parsing errors are plain text from clap (still exit `2`). The collector client has no automatic retries, and there is no `--dry-run` yet (#14).

The cross-CLI contract is being discussed in https://github.com/dipankar/.github/discussions/3. Don't change error shapes or exit codes in passing.

Other conventions:

- Privacy matters here: raw IP addresses must never be stored or logged; use `IpHasher` from `src/privacy.rs`. Read `documentation/docs/collector/privacy.md` before touching anything that records request data.
- Tests must not need network access or a real S3 bucket. Existing tests use temporary directories and an unreachable S3 endpoint.
- When you add or change a command, update the matching page in `documentation/docs/`.

## What not to touch

- `README.md` and `LICENSE`.
- `analytics.js` behaviour around consent and storage, unless the issue is about it.
- The DuckDB schema in `src/db/schema.rs` and the manifest format in `src/models/manifest.rs`. Existing local databases and buckets depend on them, so discuss changes in an issue first.
- Version numbers and release packaging. The maintainer handles releases.

## Picking work

Open issues are on the roadmap board: https://github.com/users/dipankar/projects/4. Issues labelled `agent-ready` name the files involved and list acceptance criteria. Start with those, and follow each issue's "Done when" checklist and test commands. Comment on the issue before starting so work isn't duplicated.
