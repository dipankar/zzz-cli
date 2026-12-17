# Installation

## Prerequisites

- **Rust 1.91.1+** (edition 2024) -- install via [rustup](https://rustup.rs/)
- **C compiler** -- required for DuckDB bundled build (gcc/clang)

zzz is not published on crates.io; install it from the Git repository or build from source.

## Install with Cargo

```bash
cargo install --git https://github.com/dipankar/zzz-cli
```

This puts `zzz` in `~/.cargo/bin`.

## Build from Source

```bash
git clone https://github.com/dipankar/zzz-cli.git
cd zzz-cli
cargo build --release
```

The binary is at `./target/release/zzz`.

Optionally, copy it to your PATH:

```bash
cp target/release/zzz ~/.local/bin/
# or
sudo cp target/release/zzz /usr/local/bin/
```

## Verify Installation

```bash
zzz --version
zzz --help
```

You should see:

```
Headless multi-site analytics CLI -- GA4 for agents

Usage: zzz [OPTIONS] <COMMAND>

Commands:
  serve      Start the analytics collector server (sidecar)
  site       Manage registered sites
  analytics  Query analytics from collector
  realtime   Real-time analytics
  gsc        Google Search Console data
  bing       Bing Webmaster Tools data
  combine    Combine analytics with webmaster data
  data       Data lifecycle management (compact, split, archive)
  db         Local database operations
  export     Export data
  help       Print this message or the help of the given subcommand(s)
```

## Build Notes

The first build takes several minutes because DuckDB is compiled from source (bundled). Subsequent builds are fast (incremental).

For a smaller binary:

```bash
cargo build --release
# Binary size is ~20-30MB due to DuckDB bundled
```
