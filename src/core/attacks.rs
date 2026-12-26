//! Square attack detection.

use crate::core::board::Board;
use crate::core::color::Color;
use crate::core::piece::{Piece, PieceKind};
use crate::core::square::Square;

/// Whether `square` is attacked by any piece of `by_color`.
///
/// # Examples
/// ```
/// use ajedrez::{Board, Color, Square, is_square_attacked};
///
/// let board = Board::starting();
/// let f3: Square = "f3".parse().unwrap();
/// assert!(is_square_attacked(&board, f3, Color::White));
/// let e4: Square = "e4".parse().unwrap();
/// assert!(!is_square_attacked(&board, e4, Color::White));
/// ```
pub fn is_square_attacked(board: &Board, square: Square, by_color: Color) -> bool {
    let sq_idx = square.index() as i32;
    let file = sq_idx % 8;
    let rank = sq_idx / 8;

    // Pawn attacks.
    let pawn_rank = match by_color {
        Color::White => rank - 1,
        Color::Black => rank + 1,
    };
    if (0..8).contains(&pawn_rank) {
        for df in [-1i32, 1] {
            let pawn_file = file + df;
            if (0..8).contains(&pawn_file) {
                let idx = pawn_rank * 8 + pawn_file;
                if let Some(piece) = board.get(Square::from_index(idx as u8).unwrap()) {
                    if piece.color == by_color && piece.kind == PieceKind::Pawn {
                        return true;
                    }
                }
            }
        }
    }

    // Knight attacks.
    for (dr, df) in [
        (-2i32, -1i32),
        (-2, 1),
        (-1, -2),
        (-1, 2),
        (1, -2),
        (1, 2),
        (2, -1),
        (2, 1),
    ] {
        let r = rank + dr;
        let f = file + df;
        if (0..8).contains(&r) && (0..8).contains(&f) {
            let idx = r * 8 + f;
            if let Some(piece) = board.get(Square::from_index(idx as u8).unwrap()) {
                if piece.color == by_color && piece.kind == PieceKind::Knight {
                    return true;
                }
            }
        }
    }

    // King attacks.
    for dr in -1i32..=1 {
        for df in -1i32..=1 {
            if dr == 0 && df == 0 {
                continue;
            }
            let r = rank + dr;
            let f = file + df;
            if (0..8).contains(&r) && (0..8).contains(&f) {
                let idx = r * 8 + f;
                if let Some(piece) = board.get(Square::from_index(idx as u8).unwrap()) {
                    if piece.color == by_color && piece.kind == PieceKind::King {
                        return true;
                    }
                }
            }
        }
    }

    // Sliding attacks: rook/queen orthogonally, bishop/queen diagonally.
    let directions: [(i32, i32); 8] = [
        (-1, 0),
        (1, 0),
        (0, -1),
        (0, 1),
        (-1, -1),
        (-1, 1),
        (1, -1),
        (1, 1),
    ];
    for (dr, df) in directions {
        let is_diagonal = dr != 0 && df != 0;
        let mut r = rank + dr;
        let mut f = file + df;
        while (0..8).contains(&r) && (0..8).contains(&f) {
            let idx = r * 8 + f;
            if let Some(piece) = board.get(Square::from_index(idx as u8).unwrap()) {
                let attacks = if is_diagonal {
                    piece.kind == PieceKind::Bishop || piece.kind == PieceKind::Queen
                } else {
                    piece.kind == PieceKind::Rook || piece.kind == PieceKind::Queen
                };
                if piece.color == by_color && attacks {
                    return true;
                }
                break;
            }
            r += dr;
            f += df;
        }
    }

    false
}

#[allow(dead_code)]
fn _use_piece(_: Piece) {}
