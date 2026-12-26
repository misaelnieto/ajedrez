//! The two sides in a game of chess.

use std::fmt;

use crate::core::error::SquareError;

/// A chess piece color.
///
/// # Examples
/// ```
/// use ajedrez::Color;
///
/// assert_eq!(Color::White.opposite(), Color::Black);
/// let c: Color = "b".parse().unwrap();
/// assert_eq!(c, Color::Black);
/// assert_eq!(Color::White.to_string(), "w");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    /// White.
    White,
    /// Black.
    Black,
}

impl Color {
    /// The other color.
    pub fn opposite(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::White => "w",
            Self::Black => "b",
        })
    }
}

impl std::str::FromStr for Color {
    type Err = SquareError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "w" | "W" => Ok(Self::White),
            "b" | "B" => Ok(Self::Black),
            _ => Err(SquareError::InvalidAlgebraic(s.to_string())),
        }
    }
}
