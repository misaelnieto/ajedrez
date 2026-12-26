//! Castling rights.

use crate::core::color::Color;

/// The castling rights of a position.
///
/// # Examples
/// ```
/// use ajedrez::{CastlingRights, CastlingSide, Color};
///
/// let mut rights = CastlingRights::ALL;
/// assert!(rights.can(Color::White, CastlingSide::Kingside));
/// assert!(rights.can(Color::Black, CastlingSide::Queenside));
///
/// rights.revoke_color(Color::White);
/// assert!(!rights.can(Color::White, CastlingSide::Kingside));
/// assert!(!rights.can(Color::White, CastlingSide::Queenside));
///
/// let none = CastlingRights::NONE;
/// assert!(!none.can(Color::Black, CastlingSide::Kingside));
///
/// let custom = CastlingRights::new(true, false, false, true);
/// assert!(custom.can(Color::White, CastlingSide::Kingside));
/// assert!(custom.can(Color::Black, CastlingSide::Queenside));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CastlingRights {
    white_kingside: bool,
    white_queenside: bool,
    black_kingside: bool,
    black_queenside: bool,
}

impl CastlingRights {
    /// No castling rights for either side.
    pub const NONE: Self = Self {
        white_kingside: false,
        white_queenside: false,
        black_kingside: false,
        black_queenside: false,
    };

    /// Full castling rights for both sides.
    pub const ALL: Self = Self {
        white_kingside: true,
        white_queenside: true,
        black_kingside: true,
        black_queenside: true,
    };

    /// Whether the given color may castle on the given side.
    pub fn can(self, color: Color, side: CastlingSide) -> bool {
        match (color, side) {
            (Color::White, CastlingSide::Kingside) => self.white_kingside,
            (Color::White, CastlingSide::Queenside) => self.white_queenside,
            (Color::Black, CastlingSide::Kingside) => self.black_kingside,
            (Color::Black, CastlingSide::Queenside) => self.black_queenside,
        }
    }

    /// Revoke all castling rights for a color.
    pub fn revoke_color(&mut self, color: Color) {
        match color {
            Color::White => {
                self.white_kingside = false;
                self.white_queenside = false;
            }
            Color::Black => {
                self.black_kingside = false;
                self.black_queenside = false;
            }
        }
    }

    /// Revoke kingside castling for a color.
    pub fn revoke_kingside(&mut self, color: Color) {
        match color {
            Color::White => self.white_kingside = false,
            Color::Black => self.black_kingside = false,
        }
    }

    /// Revoke queenside castling for a color.
    pub fn revoke_queenside(&mut self, color: Color) {
        match color {
            Color::White => self.white_queenside = false,
            Color::Black => self.black_queenside = false,
        }
    }

    /// Construct from four booleans.
    pub const fn new(
        white_kingside: bool,
        white_queenside: bool,
        black_kingside: bool,
        black_queenside: bool,
    ) -> Self {
        Self {
            white_kingside,
            white_queenside,
            black_kingside,
            black_queenside,
        }
    }
}

/// Which side of the board castling happens on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastlingSide {
    /// Kingside (short) castling.
    Kingside,
    /// Queenside (long) castling.
    Queenside,
}
