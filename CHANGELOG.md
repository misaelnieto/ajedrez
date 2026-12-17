# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial experimental `gui/` crate with an `iced`-based desktop GUI scaffold for the chessboard.
- `wasm/` crate (`ajedrez-wasm`) with `wasm-bindgen` bindings exposing a `Game` API (create from initial position/FEN, export FEN/ASCII, query turn, make moves, list intrinsic moves).
- `color` Cargo feature (default-enabled) to gate ANSI board coloring; `colored` is now an optional dependency for non-terminal/WASM builds.
- Dual licensing files (`LICENSE-MIT`, `LICENSE-APACHE`) and expanded README/package metadata.

### Changed

- CI workflow (`.github/workflows/rust.yml`) updated to use `actions/checkout@v4` and `dtolnay/rust-toolchain`, and to run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace --verbose`.
- Workspace configuration updated (resolver `3`, added `wasm` member).
- `ChessBoard` ASCII/Unicode rendering adjusted for portable builds: ANSI styling is feature-gated and empty squares render as `·` when color is disabled.

### Removed

- Removed empty/broken test scaffolding (`tests/tests.rs` and an unused `mod tests;` from `tests/test_piece.rs`).
