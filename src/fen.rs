#![allow(missing_docs)]
//! FEN parsing and serialization for [`Position`].
//!
//! This module is gated behind the `fen` feature (enabled by default) and
//! is the only place in the crate that depends on `pest`.

use std::str::FromStr;

use pest::Parser;
use pest_derive::Parser;

use crate::{Board, CastlingRights, Color, Piece, PieceKind, Position, PositionError, Square};

#[derive(Parser)]
#[grammar = "fen.pest"]
#[allow(missing_docs)]
struct FENParser;

/// Error returned when parsing a FEN string fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FenError {
    /// The FEN string could not be parsed by the grammar.
    #[error("invalid FEN string")]
    InvalidFen,
    /// The parsed fields did not form a valid position.
    #[error("invalid position: {0}")]
    InvalidPosition(PositionError),
}

impl From<PositionError> for FenError {
    fn from(err: PositionError) -> Self {
        FenError::InvalidPosition(err)
    }
}

impl FromStr for Position {
    type Err = FenError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parsed = FENParser::parse(Rule::fen_board, s).map_err(|_| FenError::InvalidFen)?;
        let mut root = parsed;
        let root = root.next().ok_or(FenError::InvalidFen)?;

        let mut board = Board::empty();
        let mut row: u8 = 0; // 0 = top rank (rank 8)
        let mut side_to_move = Color::White;
        let mut castling = CastlingRights::NONE;
        let mut en_passant: Option<Square> = None;
        let mut halfmove_clock: u32 = 0;
        let mut fullmove_number: u32 = 1;

        for p0 in root.into_inner() {
            match p0.as_rule() {
                Rule::rank => {
                    let mut col: u8 = 0;
                    for p1 in p0.into_inner() {
                        let p2 = p1.into_inner().peek().ok_or(FenError::InvalidFen)?;
                        if p2.as_rule() == Rule::empty_squares {
                            let blanks: usize =
                                p2.as_str().parse().map_err(|_| FenError::InvalidFen)?;
                            for _ in 0..blanks {
                                // leave empty
                                col += 1;
                            }
                        } else {
                            let piece = to_piece(p2.as_rule()).ok_or(FenError::InvalidFen)?;
                            let rank_idx = 7u8 - row;
                            let sq = Square::from_index(rank_idx * 8 + col)
                                .map_err(|_| FenError::InvalidFen)?;
                            board.set(sq, piece);
                            col += 1;
                        }
                    }
                    let _ = col;
                }
                Rule::RANK_SEPARATOR => {
                    row += 1;
                }
                Rule::active_color => {
                    side_to_move = p0.as_str().parse().map_err(|_| FenError::InvalidFen)?;
                }
                Rule::castling => {
                    let s = p0.as_str();
                    castling = CastlingRights::new(
                        s.contains('K'),
                        s.contains('Q'),
                        s.contains('k'),
                        s.contains('q'),
                    );
                }
                Rule::no_castling => {
                    castling = CastlingRights::NONE;
                }
                Rule::en_passant_square => {
                    en_passant = Some(p0.as_str().parse().map_err(|_| FenError::InvalidFen)?);
                }
                Rule::no_passant_square => {
                    en_passant = None;
                }
                Rule::half_moves => {
                    halfmove_clock = p0.as_str().parse().map_err(|_| FenError::InvalidFen)?;
                }
                Rule::full_moves => {
                    fullmove_number = p0.as_str().parse().map_err(|_| FenError::InvalidFen)?;
                }
                _ => {}
            }
        }

        let pos = Position::new(
            board,
            side_to_move,
            castling,
            en_passant,
            halfmove_clock,
            fullmove_number,
        )
        .map_err(FenError::InvalidPosition)?;
        Ok(pos)
    }
}

impl Position {
    /// Parse a FEN string into a position.
    pub fn from_fen(s: &str) -> Result<Self, FenError> {
        s.parse()
    }

    /// Serialize this position to a FEN string.
    pub fn to_fen(&self) -> String {
        let mut out = String::new();
        for rank in (0..8u8).rev() {
            let mut empty = 0u8;
            for file in 0..8u8 {
                let sq = Square::from_index(rank * 8 + file).unwrap();
                match self.board().get(sq) {
                    Some(piece) => {
                        if empty > 0 {
                            out.push(char::from_digit(empty as u32, 10).unwrap());
                            empty = 0;
                        }
                        out.push(piece_to_char(piece.kind, piece.color));
                    }
                    None => empty += 1,
                }
            }
            if empty > 0 {
                out.push(char::from_digit(empty as u32, 10).unwrap());
            }
            if rank > 0 {
                out.push('/');
            }
        }
        out.push(' ');
        out.push_str(&self.side_to_move().to_string());
        out.push(' ');

        // Castling.
        let mut castling_str = String::new();
        if self
            .castling()
            .can(Color::White, crate::CastlingSide::Kingside)
        {
            castling_str.push('K');
        }
        if self
            .castling()
            .can(Color::White, crate::CastlingSide::Queenside)
        {
            castling_str.push('Q');
        }
        if self
            .castling()
            .can(Color::Black, crate::CastlingSide::Kingside)
        {
            castling_str.push('k');
        }
        if self
            .castling()
            .can(Color::Black, crate::CastlingSide::Queenside)
        {
            castling_str.push('q');
        }
        if castling_str.is_empty() {
            castling_str.push('-');
        }
        out.push_str(&castling_str);
        out.push(' ');

        // En passant.
        match self.en_passant() {
            Some(sq) => out.push_str(&sq.to_string().to_lowercase()),
            None => out.push('-'),
        }
        out.push(' ');

        out.push_str(&self.halfmove_clock().to_string());
        out.push(' ');
        out.push_str(&self.fullmove_number().to_string());
        out
    }
}

fn to_piece(rule: Rule) -> Option<Piece> {
    match rule {
        Rule::white_bishop => Some(Piece::new(Color::White, PieceKind::Bishop)),
        Rule::white_king => Some(Piece::new(Color::White, PieceKind::King)),
        Rule::white_knight => Some(Piece::new(Color::White, PieceKind::Knight)),
        Rule::white_pawn => Some(Piece::new(Color::White, PieceKind::Pawn)),
        Rule::white_queen => Some(Piece::new(Color::White, PieceKind::Queen)),
        Rule::white_rook => Some(Piece::new(Color::White, PieceKind::Rook)),
        Rule::black_bishop => Some(Piece::new(Color::Black, PieceKind::Bishop)),
        Rule::black_king => Some(Piece::new(Color::Black, PieceKind::King)),
        Rule::black_knight => Some(Piece::new(Color::Black, PieceKind::Knight)),
        Rule::black_pawn => Some(Piece::new(Color::Black, PieceKind::Pawn)),
        Rule::black_queen => Some(Piece::new(Color::Black, PieceKind::Queen)),
        Rule::black_rook => Some(Piece::new(Color::Black, PieceKind::Rook)),
        _ => None,
    }
}

fn piece_to_char(kind: PieceKind, color: Color) -> char {
    let base = match kind {
        PieceKind::Pawn => 'p',
        PieceKind::Knight => 'n',
        PieceKind::Bishop => 'b',
        PieceKind::Rook => 'r',
        PieceKind::Queen => 'q',
        PieceKind::King => 'k',
    };
    if color == Color::White {
        base.to_ascii_uppercase()
    } else {
        base
    }
}
