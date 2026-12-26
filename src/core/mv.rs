//! Moves.

use crate::core::piece::PromotionPiece;
use crate::core::square::Square;

/// The kind of a move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveKind {
    /// A normal, non-capturing move.
    Normal,
    /// A capturing move.
    Capture,
    /// A pawn's initial two-square push.
    DoublePawnPush,
    /// An en passant capture.
    EnPassant,
    /// Kingside castling.
    CastleKingside,
    /// Queenside castling.
    CastleQueenside,
    /// A promotion.
    Promotion(PromotionPiece),
}

/// A chess move.
///
/// # Examples
/// ```
/// use ajedrez::{Move, MoveKind, PromotionPiece, Square};
///
/// let from: Square = "e2".parse().unwrap();
/// let to: Square = "e4".parse().unwrap();
/// let mv = Move::with_kind(from, to, MoveKind::DoublePawnPush);
/// assert_eq!(mv.to_string(), "e2e4");
/// assert_eq!(Move::new(from, to).kind, MoveKind::Normal);
///
/// let promo = Move::with_kind(
///     "a7".parse().unwrap(),
///     "a8".parse().unwrap(),
///     MoveKind::Promotion(PromotionPiece::Queen),
/// );
/// assert_eq!(promo.to_string(), "a7a8q");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    /// Origin square.
    pub from: Square,
    /// Destination square.
    pub to: Square,
    /// Kind of move.
    pub kind: MoveKind,
}

impl Move {
    /// Create a normal move.
    pub const fn new(from: Square, to: Square) -> Self {
        Self {
            from,
            to,
            kind: MoveKind::Normal,
        }
    }

    /// Create a move with an explicit kind.
    pub const fn with_kind(from: Square, to: Square, kind: MoveKind) -> Self {
        Self { from, to, kind }
    }
}

impl std::fmt::Display for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.from, self.to)?;
        if let MoveKind::Promotion(promo) = self.kind {
            let c = match promo {
                PromotionPiece::Queen => 'q',
                PromotionPiece::Rook => 'r',
                PromotionPiece::Bishop => 'b',
                PromotionPiece::Knight => 'n',
            };
            write!(f, "{}", c)?;
        }
        Ok(())
    }
}
