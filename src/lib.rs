//! # Ajedrez
//!
//! Core chess rules and position state for applications.
//!
//! Optional format adapters (FEN, PGN) are available behind the `fen` and `pgn`
//! features (enabled by default), and presentation helpers live in [`render`].
//!
//! ## Example: creating a position
//! ```
//! use ajedrez::{Color, Position};
//!
//! let pos = Position::initial();
//! assert_eq!(pos.side_to_move(), Color::White);
//! assert_eq!(pos.legal_moves().len(), 20);
//! ```
//!
//! ## Example: applying a move
//! ```
//! use ajedrez::{Color, Move, MoveKind, Position, Square};
//!
//! let pos = Position::initial();
//! let mv = Move::with_kind(
//!     "e2".parse::<Square>().unwrap(),
//!     "e4".parse::<Square>().unwrap(),
//!     MoveKind::DoublePawnPush,
//! );
//! let new = pos.apply_move(mv).unwrap();
//! assert_eq!(new.side_to_move(), Color::Black);
//! ```
//!
//! ## Example: legal moves from a square
//! ```
//! use ajedrez::{MoveKind, Position, Square};
//!
//! let pos = Position::initial();
//! let moves = pos.legal_moves_from("e2".parse::<Square>().unwrap());
//! assert_eq!(moves.len(), 2);
//! ```
//!
//! ## Example: FEN roundtrip
//! ```
//! use ajedrez::Position;
//!
//! let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
//! let pos = Position::from_fen(fen).unwrap();
//! assert_eq!(pos.to_fen(), fen);
//! assert_eq!(pos, Position::initial());
//! ```
//!
//! ## Example: SAN notation
//! ```
//! use ajedrez::{Move, MoveKind, Position, Square};
//!
//! let pos = Position::initial();
//! let mv = Move::with_kind(
//!     "e2".parse::<Square>().unwrap(),
//!     "e4".parse::<Square>().unwrap(),
//!     MoveKind::DoublePawnPush,
//! );
//! assert_eq!(pos.san(mv), "e4");
//!
//! let parsed = pos.parse_san("Nf3").unwrap();
//! assert_eq!(parsed.to_string(), "g1f3");
//! ```
//!
//! ## Example: UCI parsing
//! ```
//! use ajedrez::Position;
//!
//! let pos = Position::initial();
//! let mv = pos.parse_uci("g1f3").unwrap();
//! assert_eq!(mv.to_string(), "g1f3");
//! ```
//!
//! ## Example: PGN export
//! ```
//! use ajedrez::PGNGame;
//!
//! let mut game = PGNGame::new("1. e4 e5 2. Nf3 Nc6 1-0").unwrap();
//! let out = game.to_pgn().unwrap();
//! assert!(out.contains("e4"));
//! assert!(out.contains("Nf3"));
//! assert!(out.contains("1-0"));
//! ```
//!
//! ## Example: Game undo
//! ```
//! use ajedrez::{Game, Move, MoveKind, Square};
//!
//! let mut game = Game::new();
//! let mv = Move::with_kind(
//!     "e2".parse::<Square>().unwrap(),
//!     "e4".parse::<Square>().unwrap(),
//!     MoveKind::DoublePawnPush,
//! );
//! game.make_move(mv).unwrap();
//! assert_eq!(game.ply(), 1);
//! let undone = game.undo().unwrap();
//! assert_eq!(undone, mv);
//! assert_eq!(game.ply(), 0);
//! ```
//!
//! ## Example: repetition detection
//! ```
//! use ajedrez::{DrawReason, Game, GameResult, Move, MoveKind, Square};
//!
//! let mut game = Game::new();
//! for _ in 0..2 {
//!     game.make_move(Move::with_kind(
//!         "g1".parse::<Square>().unwrap(),
//!         "f3".parse::<Square>().unwrap(),
//!         MoveKind::Normal,
//!     ))
//!     .unwrap();
//!     game.make_move(Move::with_kind(
//!         "g8".parse::<Square>().unwrap(),
//!         "f6".parse::<Square>().unwrap(),
//!         MoveKind::Normal,
//!     ))
//!     .unwrap();
//!     game.make_move(Move::with_kind(
//!         "f3".parse::<Square>().unwrap(),
//!         "g1".parse::<Square>().unwrap(),
//!         MoveKind::Normal,
//!     ))
//!     .unwrap();
//!     game.make_move(Move::with_kind(
//!         "f6".parse::<Square>().unwrap(),
//!         "g8".parse::<Square>().unwrap(),
//!         MoveKind::Normal,
//!     ))
//!     .unwrap();
//! }
//! assert!(game.is_repetition());
//! assert_eq!(
//!     game.result(),
//!     Some(GameResult::Draw(DrawReason::Repetition))
//! );
//! ```
//!
//! ## Example: promotion and SAN check
//! ```
//! use ajedrez::{Move, MoveKind, Position, Square};
//!
//! let fen = "8/P7/8/8/8/8/8/4K2k w - - 0 1";
//! let pos = Position::from_fen(fen).unwrap();
//! let mv = Move::with_kind(
//!     "a7".parse::<Square>().unwrap(),
//!     "a8".parse::<Square>().unwrap(),
//!     MoveKind::Promotion(ajedrez::PromotionPiece::Queen),
//! );
//! assert_eq!(pos.san(mv), "a8=Q+");
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod core;
pub mod render;

#[cfg(feature = "fen")]
pub mod fen;

#[cfg(feature = "pgn")]
pub mod pgn;

pub use core::*;
pub use render::{ascii, highlighted, unicode};

#[cfg(feature = "fen")]
pub use fen::FenError;

#[cfg(feature = "pgn")]
pub use pgn::PGNGame;
