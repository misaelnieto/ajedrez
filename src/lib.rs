//! # Ajedrez
//!
//! Core chess rules and position state for applications.
//!
//! Optional format adapters (FEN, PGN) are available behind the `fen` and `pgn`
//! features (enabled by default), and presentation helpers live in [`render`].
//!
//! ## Example
//! ```
//! use ajedrez::{Color, Move, MoveKind, Position, Square};
//!
//! let pos = Position::initial();
//! let mv = Move::with_kind("e2".parse::<Square>().unwrap(), "e4".parse::<Square>().unwrap(), MoveKind::DoublePawnPush);
//! let new = pos.apply_move(mv).unwrap();
//! assert_eq!(new.side_to_move(), Color::Black);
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
