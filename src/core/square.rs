//! Squares on the 8x8 chessboard.

use std::fmt;
use std::fmt::Write;
use std::str::FromStr;

use crate::core::error::SquareError;

/// A file (column) on the chessboard, from `a` to `h`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum File {
    /// File a.
    A = 0,
    /// File b.
    B = 1,
    /// File c.
    C = 2,
    /// File d.
    D = 3,
    /// File e.
    E = 4,
    /// File f.
    F = 5,
    /// File g.
    G = 6,
    /// File h.
    H = 7,
}

impl File {
    /// All files in order.
    pub const ALL: [Self; 8] = [
        Self::A,
        Self::B,
        Self::C,
        Self::D,
        Self::E,
        Self::F,
        Self::G,
        Self::H,
    ];

    /// Create a file from a zero-based index.
    pub fn from_index(index: u8) -> Result<Self, SquareError> {
        match index {
            0 => Ok(Self::A),
            1 => Ok(Self::B),
            2 => Ok(Self::C),
            3 => Ok(Self::D),
            4 => Ok(Self::E),
            5 => Ok(Self::F),
            6 => Ok(Self::G),
            7 => Ok(Self::H),
            _ => Err(SquareError::InvalidIndex(index)),
        }
    }

    /// Zero-based index of this file.
    pub const fn index(self) -> u8 {
        self as u8
    }

    /// The character representing this file.
    pub const fn to_char(self) -> char {
        (b'a' + self as u8) as char
    }
}

impl fmt::Display for File {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_char(self.to_char())
    }
}

impl FromStr for File {
    type Err = SquareError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => match c {
                'a' | 'A' => Ok(Self::A),
                'b' | 'B' => Ok(Self::B),
                'c' | 'C' => Ok(Self::C),
                'd' | 'D' => Ok(Self::D),
                'e' | 'E' => Ok(Self::E),
                'f' | 'F' => Ok(Self::F),
                'g' | 'G' => Ok(Self::G),
                'h' | 'H' => Ok(Self::H),
                _ => Err(SquareError::InvalidFile(c)),
            },
            _ => Err(SquareError::InvalidAlgebraic(s.to_string())),
        }
    }
}

/// A rank (row) on the chessboard, from `1` to `8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Rank {
    /// Rank 1 (white's back rank).
    R1 = 0,
    /// Rank 2.
    R2 = 1,
    /// Rank 3.
    R3 = 2,
    /// Rank 4.
    R4 = 3,
    /// Rank 5.
    R5 = 4,
    /// Rank 6.
    R6 = 5,
    /// Rank 7.
    R7 = 6,
    /// Rank 8 (black's back rank).
    R8 = 7,
}

impl Rank {
    /// All ranks in order.
    pub const ALL: [Self; 8] = [
        Self::R1,
        Self::R2,
        Self::R3,
        Self::R4,
        Self::R5,
        Self::R6,
        Self::R7,
        Self::R8,
    ];

    /// Create a rank from a zero-based index (0 = rank 1).
    pub fn from_index(index: u8) -> Result<Self, SquareError> {
        match index {
            0 => Ok(Self::R1),
            1 => Ok(Self::R2),
            2 => Ok(Self::R3),
            3 => Ok(Self::R4),
            4 => Ok(Self::R5),
            5 => Ok(Self::R6),
            6 => Ok(Self::R7),
            7 => Ok(Self::R8),
            _ => Err(SquareError::InvalidIndex(index)),
        }
    }

    /// Create a rank from a human number (1..=8).
    pub fn from_number(number: u8) -> Result<Self, SquareError> {
        if !(1..=8).contains(&number) {
            return Err(SquareError::InvalidRank(number));
        }
        Self::from_index(number - 1)
    }

    /// Zero-based index of this rank (0 = rank 1).
    pub const fn index(self) -> u8 {
        self as u8
    }

    /// Human number of this rank (1..=8).
    pub const fn number(self) -> u8 {
        self as u8 + 1
    }
}

impl fmt::Display for Rank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.number())
    }
}

impl FromStr for Rank {
    type Err = SquareError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.parse::<u8>() {
            Ok(n) => Self::from_number(n),
            Err(_) => Err(SquareError::InvalidAlgebraic(s.to_string())),
        }
    }
}

/// A square on the chessboard, stored as a compact 0..64 index.
///
/// Index 0 is `a1`, index 7 is `h1`, index 56 is `a8`, index 63 is `h8`.
///
/// # Examples
/// ```
/// use ajedrez::{File, Rank, Square};
///
/// let sq = Square::from_file_rank(File::E, Rank::R4);
/// assert_eq!(sq.to_string(), "e4");
/// assert_eq!(sq.index(), 28);
/// assert_eq!(sq.file(), File::E);
/// assert_eq!(sq.rank(), Rank::R4);
///
/// let parsed: Square = "e4".parse().unwrap();
/// assert_eq!(parsed, sq);
/// assert_eq!(Rank::from_number(4).unwrap(), Rank::R4);
/// assert_eq!(File::from_index(4).unwrap(), File::E);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Square(u8);

impl Square {
    /// Total number of squares.
    pub const COUNT: usize = 64;

    /// Create a square from a zero-based index.
    pub fn from_index(index: u8) -> Result<Self, SquareError> {
        if index >= 64 {
            return Err(SquareError::InvalidIndex(index));
        }
        Ok(Self(index))
    }

    /// Create a square from a file and a rank.
    pub const fn from_file_rank(file: File, rank: Rank) -> Self {
        Self(rank.index() * 8 + file.index())
    }

    /// Zero-based index of this square.
    pub const fn index(self) -> u8 {
        self.0
    }

    /// File of this square.
    pub fn file(self) -> File {
        File::from_index(self.0 % 8).expect("file index is always valid")
    }

    /// Rank of this square.
    pub fn rank(self) -> Rank {
        Rank::from_index(self.0 / 8).expect("rank index is always valid")
    }

    /// Algebraic name of this square, e.g. `"e4"`.
    pub fn to_algebraic(self) -> String {
        format!("{}{}", self.file(), self.rank())
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.file(), self.rank())
    }
}

impl FromStr for Square {
    type Err = SquareError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();
        match (chars.next(), chars.next(), chars.next()) {
            (Some(file_char), Some(rank_char), None) => {
                let file = File::from_str(&file_char.to_string())?;
                let rank = Rank::from_str(&rank_char.to_string())?;
                Ok(Self::from_file_rank(file, rank))
            }
            _ => Err(SquareError::InvalidAlgebraic(s.to_string())),
        }
    }
}
