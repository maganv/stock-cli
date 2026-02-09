# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Run Commands

```bash
cargo build                        # Debug build
cargo build --release              # Release build
cargo run -- [OPTIONS] [TICKER]    # Run with arguments
cargo check                        # Type-check without building
cargo clippy                       # Lint
cargo fmt --check                  # Check formatting
cargo fmt                          # Auto-format
```

No test suite exists yet. Standard `cargo test` will work once tests are added.

## What This Project Does

stock-cli is a Rust CLI tool for tracking stock prices via Yahoo Finance. Users maintain a persistent watchlist of tickers and view current prices with color-coded changes (green=up, red=down). Prices are displayed in SEK.

## Architecture

Single-file application in `src/main.rs` (~138 lines) with these components:

- **`Cli` struct** — clap-derived argument parser. Supports `--add <TICKER>` to add to watchlist, or a positional `[TICKER]` to view a specific stock.
- **`Config` struct** — manages the watchlist persisted as JSON at `~/.config/stock-cli/tickers.json`. Handles load/save with automatic directory creation and duplicate prevention.
- **`fetch_and_display()`** — async function that fetches 7 days of Yahoo Finance history, computes price change from the previous trading day, and prints colored output.
- **`main()`** — orchestrates config loading, ticker addition, and sequential display of watchlist or single ticker.

## Dependencies

- `yahoo_finance_api` — stock data fetching
- `tokio` (full) — async runtime
- `clap` (derive) — CLI parsing
- `serde` / `serde_json` — config serialization
- `dirs` — home directory resolution
- `colored` — terminal colors
- `time` — date/time handling

## Notes

- Rust edition 2024, toolchain 1.93.0
- Ticker fetching is currently sequential; could be parallelized with `tokio::join!` or similar
