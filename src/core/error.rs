//! Typed errors for the chess core.

use thiserror::Error;

/// Error returned when a square cannot be constructed or parsed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum SquareError {
    /// The file is outside `'a'..'h'`.
    #[error("invalid file: expected 'a'..'h', got {0:?}")]
    InvalidFile(char),
    /// The rank is outside `1..=8`.
    #[error("invalid rank: expected 1..=8, got {0}")]
    InvalidRank(u8),
    /// The square index is outside `0..64`.
    #[error("invalid square index: expected 0..64, got {0}")]
    InvalidIndex(u8),
    /// The algebraic string is not a valid square name.
    #[error("invalid algebraic square: {0}")]
    InvalidAlgebraic(String),
}

/// Error returned when a move cannot be applied to a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum MoveError {
    /// The origin square is empty.
    #[error("no piece on the origin square")]
    NoPieceOnOrigin,
    /// The piece on the origin belongs to the opponent.
    #[error("the piece on the origin belongs to the opponent")]
    OpponentPieceOnOrigin,
    /// The move is geometrically illegal.
    #[error("illegal movement")]
    IllegalMovement,
    /// The destination square holds a piece of the same color.
    #[error("the destination square holds an allied piece")]
    OwnPieceOnDestination,
    /// The move kind does not match the board state.
    #[error("the move kind does not match the board")]
    InvalidMoveKind,
    /// A promotion move is missing its promotion piece.
    #[error("a promotion move requires a promotion piece")]
    MissingPromotion,
    /// The promotion piece is not allowed.
    #[error("invalid promotion piece")]
    InvalidPromotion,
    /// The move would leave the mover's king in check.
    #[error("the move leaves the king in check")]
    LeavesKingInCheck,
    /// The move kind is not yet supported.
    #[error("this move kind is not yet supported")]
    UnsupportedMoveKind,
    /// Castling is not allowed in the current position.
    #[error("castling is not allowed")]
    CastlingNotAllowed,
}

/// Error returned when a position cannot be constructed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum PositionError {
    /// The position has no white king.
    #[error("missing white king")]
    MissingWhiteKing,
    /// The position has no black king.
    #[error("missing black king")]
    MissingBlackKing,
    /// The position has more than one white king.
    #[error("too many white kings")]
    TooManyWhiteKings,
    /// The position has more than one black king.
    #[error("too many black kings")]
    TooManyBlackKings,
    /// A pawn is placed on the first or eighth rank.
    #[error("a pawn is placed on the first or eighth rank")]
    PawnOnBackRank,
    /// The en passant square is inconsistent with the side to move.
    #[error("inconsistent en passant square")]
    InconsistentEnPassant,
    /// The side that is not to move is in check.
    #[error("the side not to move is in check")]
    SideToMoveInCheck,
    /// The fullmove number is zero.
    #[error("fullmove number must be at least 1")]
    InvalidFullmoveNumber,
}
