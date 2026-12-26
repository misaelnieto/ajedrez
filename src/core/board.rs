//! Compact 64-square board.

use crate::core::color::Color;
use crate::core::piece::{Piece, PieceKind};
use crate::core::square::Square;

/// A compact chessboard: one optional piece per square.
///
/// # Examples
/// ```
/// use ajedrez::{Board, Color, Piece, PieceKind, Square};
///
/// let mut board = Board::empty();
/// let sq: Square = "e4".parse().unwrap();
/// board.set(sq, Piece::new(Color::White, PieceKind::Queen));
/// assert_eq!(board.get(sq).unwrap().kind, PieceKind::Queen);
///
/// let captured = board.move_piece(sq, "e5".parse().unwrap());
/// assert!(captured.is_none());
/// assert!(board.get(sq).is_none());
/// assert_eq!(board.get("e5".parse::<Square>().unwrap()).unwrap().kind, PieceKind::Queen);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Board {
    squares: [Option<Piece>; 64],
}

impl Board {
    /// An empty board.
    pub const fn empty() -> Self {
        Self {
            squares: [None; 64],
        }
    }

    /// The standard starting position's board.
    pub fn starting() -> Self {
        let mut board = Self::empty();
        let back = [
            PieceKind::Rook,
            PieceKind::Knight,
            PieceKind::Bishop,
            PieceKind::Queen,
            PieceKind::King,
            PieceKind::Bishop,
            PieceKind::Knight,
            PieceKind::Rook,
        ];
        for (i, kind) in back.iter().enumerate() {
            board.set(
                Square::from_index(i as u8).unwrap(),
                Piece::new(Color::White, *kind),
            );
            board.set(
                Square::from_index((56 + i) as u8).unwrap(),
                Piece::new(Color::Black, *kind),
            );
        }
        for i in 0..8u8 {
            board.set(
                Square::from_index(8 + i).unwrap(),
                Piece::new(Color::White, PieceKind::Pawn),
            );
            board.set(
                Square::from_index(48 + i).unwrap(),
                Piece::new(Color::Black, PieceKind::Pawn),
            );
        }
        board
    }

    /// Get the piece on a square, if any.
    pub fn get(&self, square: Square) -> Option<Piece> {
        self.squares[square.index() as usize]
    }

    /// Set the piece on a square.
    pub fn set(&mut self, square: Square, piece: Piece) {
        self.squares[square.index() as usize] = Some(piece);
    }

    /// Clear a square.
    pub fn clear(&mut self, square: Square) {
        self.squares[square.index() as usize] = None;
    }

    /// Move a piece from one square to another, returning the captured piece.
    pub fn move_piece(&mut self, from: Square, to: Square) -> Option<Piece> {
        let piece = self.squares[from.index() as usize].take();
        let captured = self.squares[to.index() as usize].take();
        self.squares[to.index() as usize] = piece;
        captured
    }

    /// Iterate over all squares with their pieces.
    pub fn iter(&self) -> impl Iterator<Item = (Square, Option<Piece>)> + '_ {
        (0u8..64).map(|i| {
            let square = Square::from_index(i).unwrap();
            (square, self.squares[i as usize])
        })
    }

    /// Find the square of the king of the given color, if present.
    pub fn find_king(&self, color: Color) -> Option<Square> {
        for i in 0u8..64 {
            if let Some(piece) = self.squares[i as usize] {
                if piece.color == color && piece.kind == PieceKind::King {
                    return Some(Square::from_index(i).unwrap());
                }
            }
        }
        None
    }

    /// Count pieces of a given kind and color.
    pub fn count(&self, color: Color, kind: PieceKind) -> usize {
        self.squares
            .iter()
            .filter(|p| p.is_some_and(|pc| pc.color == color && pc.kind == kind))
            .count()
    }
}
