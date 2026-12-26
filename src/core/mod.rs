//! Core chess domain types.

mod attacks;
mod board;
mod castling;
mod color;
mod error;
mod game;
mod mv;
mod piece;
mod position;
mod rules;
mod square;

pub use attacks::is_square_attacked;
pub use board::Board;
pub use castling::{CastlingRights, CastlingSide};
pub use color::Color;
pub use error::{MoveError, PositionError, SquareError};
pub use game::Game;
pub use mv::{Move, MoveKind};
pub use piece::{Piece, PieceKind, PromotionPiece};
pub use position::{DrawReason, GameResult, Position};
pub use square::{File, Rank, Square};
