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
- Read-only/testability accessors on `PGNGame` (`play_silently`, `metadata`, `game_result`, `moves_count`, `board`, `as_fen`) for playing games without printing to stdout.
- `Default` implementation for `ChessBoard`.

### Changed

- CI workflow (`.github/workflows/rust.yml`) updated to use `actions/checkout@v4` and `dtolnay/rust-toolchain`, and to run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace --verbose`.
- Workspace configuration updated (resolver `3`, added `wasm` member).
- `ChessBoard` ASCII/Unicode rendering adjusted for portable builds: ANSI styling is feature-gated and empty squares render as `·` when color is disabled.
- `PGNGame::new` now returns `None` on invalid PGN instead of panicking, and move errors are propagated instead of unwrapped.
- PGN integration tests rewritten as assertion-based tests (move counts, game result, metadata, final FEN, board state and expected errors) without stdout output.
- Clippy cleanups across the workspace (`src/lib.rs`, `src/fen.rs`, `gui/src/main.rs`, `tests/test_board.rs`) and doc examples fixed so doctests compile and pass.

### Fixed

- `ChessBoard::find_king` now returns the king position instead of always returning `None`.
- PGN `game_result` parsing previously read from an empty pair and always produced an empty string; it now uses the parsed node text.
- Broken doctest examples for FEN parsing and check detection.

### Removed

- Removed empty/broken test scaffolding (`tests/tests.rs` and an unused `mod tests;` from `tests/test_piece.rs`).
- Removed the unused `regex` dependency and the dead `Rank2Index` trait.
