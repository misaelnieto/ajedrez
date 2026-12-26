//! Presentation helpers for a [`Position`](crate::core::Position).

use crate::Color;
use crate::PieceKind;
use crate::Position;
use crate::Square;

/// Render a position as ASCII letters.
pub fn ascii(pos: &Position) -> String {
    render(pos, false, &[])
}

/// Render a position with Unicode chess symbols.
pub fn unicode(pos: &Position) -> String {
    render(pos, true, &[])
}

/// Render with a set of highlighted squares.
pub fn highlighted(pos: &Position, squares: &[Square]) -> String {
    render(pos, true, squares)
}

fn render(pos: &Position, unicode: bool, highlighted: &[Square]) -> String {
    let mut out = String::new();
    out.push_str("    a   b   c   d   e   f   g   h\n");
    out.push_str("  +---+---+---+---+---+---+---+---+\n");
    for rank in (0..8).rev() {
        out.push_str(&format!("{} |", rank + 1));
        for file in 0..8 {
            let sq = Square::from_index(rank * 8 + file).unwrap();
            let token = match pos.board().get(sq) {
                Some(piece) => {
                    if unicode {
                        unicode_symbol(piece.color, piece.kind)
                    } else {
                        ascii_symbol(piece.color, piece.kind)
                    }
                }
                None => " ".to_string(),
            };
            if highlighted.contains(&sq) {
                out.push_str(&format!("[{}] |", token));
            } else {
                out.push_str(&format!(" {}  |", token));
            }
        }
        out.push_str(&format!(" {}\n", rank + 1));
        out.push_str("  +---+---+---+---+---+---+---+---+\n");
    }
    out.push_str("    a   b   c   d   e   f   g   h\n");
    out
}

fn ascii_symbol(color: Color, kind: PieceKind) -> String {
    let ch = match kind {
        PieceKind::Pawn => 'p',
        PieceKind::Knight => 'n',
        PieceKind::Bishop => 'b',
        PieceKind::Rook => 'r',
        PieceKind::Queen => 'q',
        PieceKind::King => 'k',
    };
    if color == Color::White {
        ch.to_ascii_uppercase().to_string()
    } else {
        ch.to_string()
    }
}

fn unicode_symbol(color: Color, kind: PieceKind) -> String {
    let ch = match (color, kind) {
        (Color::White, PieceKind::King) => '♔',
        (Color::White, PieceKind::Queen) => '♕',
        (Color::White, PieceKind::Rook) => '♖',
        (Color::White, PieceKind::Bishop) => '♗',
        (Color::White, PieceKind::Knight) => '♘',
        (Color::White, PieceKind::Pawn) => '♙',
        (Color::Black, PieceKind::King) => '♚',
        (Color::Black, PieceKind::Queen) => '♛',
        (Color::Black, PieceKind::Rook) => '♜',
        (Color::Black, PieceKind::Bishop) => '♝',
        (Color::Black, PieceKind::Knight) => '♞',
        (Color::Black, PieceKind::Pawn) => '♟',
    };
    ch.to_string()
}
