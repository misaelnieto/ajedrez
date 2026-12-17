//! # Ajedrez: A Chess Library in Rust
//!
//! Ajedrez is a Rust library for representing and manipulating chess games. It
//! provides tools for working with chessboards, pieces, moves, and game states.
//!
//! ## Features
//! - Full representation of a chessboard and its pieces.
//! - Move generation for all pieces, including special moves like castling and
//!   en passant.
//! - Parsing and generating FEN strings for board states.
//! - Support for PGN parsing and move representation.
//! - Utilities for detecting check, checkmate, and valid moves.
//!
//! ## Example: Creating a Chessboard and Making Moves
//! ```rust
//! use ajedrez::{ChessBoard, Color, PieceType};
//!
//! fn main() {
//!     let mut board = ChessBoard::new();
//!
//!     // Set up a custom position
//!     board.set_piece(1, &'e', Color::White, PieceType::Pawn);
//!     board.set_piece(8, &'e', Color::Black, PieceType::King);
//!
//!     // Print the board
//!     println!("{}", board.as_str());
//!
//!     // Generate moves for a white pawn
//!     let moves = board.generate_intrinsic_pawn_moves((6, 4));
//!     for mov in moves {
//!         println!("Pawn can move from {:?} to {:?}", mov.from, mov.to);
//!     }
//! }
//! ```
//!
//! ## Advanced Usage
//!
//! ### Parsing FEN Strings
//! Ajedrez supports parsing FEN strings to initialize board states. This is
//! useful for loading games or testing specific scenarios.
//!
//! ```rust
//! use ajedrez::{BoardAsFEN, ChessBoard, FENStringParsing};
//! use std::str::FromStr;
//!
//! fn main() {
//!     let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
//!     let board = fen.parse_fen().unwrap();
//!     assert_eq!(fen, board.as_fen());
//!
//!     // Or via `FromStr`
//!     let board = ChessBoard::from_str(fen).unwrap();
//!     assert_eq!(fen, board.as_fen());
//! }
//! ```
//!
//! ### Detecting Check and Checkmate
//! The library provides utilities to detect if a king is in check or checkmate.
//!
//! ```rust
//! use ajedrez::{ChessBoard, Color, PieceType};
//!
//! fn main() {
//!     let mut board = ChessBoard::new();
//!
//!     // Set up a position where the black king is in check
//!     board.set_piece(8, &'h', Color::Black, PieceType::King);
//!     board.set_piece(7, &'g', Color::White, PieceType::Queen);
//!     board.set_piece(6, &'f', Color::White, PieceType::King);
//!
//!     let black_king_pos = (0, 7); // h8
//!     assert!(board.is_king_in_check(black_king_pos));
//!     println!("The black king is in check!");
//! }
//! ```
//!
//! ### Generating Moves
//! Ajedrez can generate valid moves for any piece on the board, taking into
//! account the rules of chess.
//!
//! ```rust
//! use ajedrez::{ChessBoard, Color, PieceType};
//!
//! fn main() {
//!     let mut board = ChessBoard::new();
//!
//!     // Place a knight on the board
//!     board.set_piece(4, &'d', Color::White, PieceType::Knight);
//!
//!     // Generate moves for the knight
//!     let moves = board.generate_intrinsic_knight_moves((4, 3));
//!     for mov in moves {
//!         println!("Knight can move from {:?} to {:?}", mov.from, mov.to);
//!     }
//! }
//! ```
//!
//! ## Additional Notes
//! - The library assumes a standard 8x8 chessboard.
//! - It is designed to be extensible for custom rules or variants of chess.
//! - Contributions and feedback are welcome!

// Copyright ⓒ 2023-2025 Noe Nieto

use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::ops::{Range, RangeInclusive};
use std::str::FromStr;
use thiserror::Error;

#[cfg(feature = "color")]
use colored::Colorize;

pub use crate::fen::{BoardAsFEN, FENStringParsing, INITIAL_FEN_BOARD};
pub use crate::pgn::{PGNGame, PieceMove};
use crate::ChessMove::{CastleKingside, CastleQueenside};
use crate::Color::{Black, White};
use crate::PieceType::{Bishop, King, Knight, Pawn, Queen, Rook};

mod fen;
mod pgn;

#[derive(Debug, PartialEq, Eq, Error)]
pub enum ParseError {
    #[error("The string is empty")]
    EmptyString,
    #[error("The string is too short")]
    StringTooShort,
    #[error("The FEN string is invalid")]
    InvalidFENString,
    #[error("The position is invalid")]
    InvalidPosition,
    #[error("The rank is invalid")]
    InvalidPositionRank,
    #[error("The file is invalid")]
    InvalidPositionFile,
    #[error("The move is useless")]
    UselessMove,
    #[error("The algebraic position is invalid")]
    InvalidAlgebraicPosition,
}

pub const BOARD_SIZE: usize = 8;
// Chessboard is 8x8
pub const BOARD_SIZE_RANGE_0: Range<usize> = 0..BOARD_SIZE;
const BOARD_SIZE_RANGE_1: RangeInclusive<usize> = 1..=BOARD_SIZE;
const RANK_BASE_U8: u8 = b'1';
const FILE_BASE_U8: u8 = b'a';
const RANK_UNICODE_USIZE_RANGE: RangeInclusive<usize> = 49..=56;
const FILE_USIZE_RANGE: RangeInclusive<usize> = 97..=104;
const FILE_CHAR_RANGE: RangeInclusive<char> = 'a'..='h';
pub const DEFAULT_KING_COL: usize = 4;
pub const DEFAULT_KINGSIDE_ROOK_COL: usize = 7;
pub const DEFAULT_QUEENSIDE_ROOK_COL: usize = 0;

/// The two different colors for the pieces
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn inverse(&self) -> Color {
        match self {
            White => Black,
            Black => White,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseColorError;

impl FromStr for Color {
    type Err = ParseColorError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err(ParseColorError);
        }
        let c: char = s.to_lowercase().chars().next().unwrap();
        match c {
            'w' => Ok(Color::White),
            'b' => Ok(Color::Black),
            _ => Err(ParseColorError),
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Color::White => {
                write!(f, "w")
            }
            Color::Black => {
                write!(f, "b")
            }
        }
    }
}

// Define an enum for the types of chess pieces
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PieceType {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

/// A Chess piece
///
/// The `Piece` structs represents an individual chess piece within the board. Besides it's basic
/// properties such as the `color` and `piece_type`, it also knows it's position on the board as the
/// `column` and `row` (As of now, they are zero based). It also has a `moves` counter, useful for
/// moves such as castling.
///
#[derive(Debug, Clone, Copy)]
pub struct Piece {
    pub color: Color,
    pub piece_type: PieceType,
    pub moves: u32,
}

impl Piece {
    pub fn new(color: Color, piece_type: PieceType) -> Self {
        Piece {
            color,
            piece_type,
            moves: 0,
        }
    }

    pub fn as_fen(&self) -> char {
        match self.color {
            Color::White => match self.piece_type {
                PieceType::Pawn => 'P',
                PieceType::Knight => 'N',
                PieceType::Bishop => 'B',
                PieceType::Rook => 'R',
                PieceType::Queen => 'Q',
                PieceType::King => 'K',
            },
            Color::Black => match self.piece_type {
                PieceType::Pawn => 'p',
                PieceType::Knight => 'n',
                PieceType::Bishop => 'b',
                PieceType::Rook => 'r',
                PieceType::Queen => 'q',
                PieceType::King => 'k',
            },
        }
    }

    pub fn new_from_algebraic(color: Color, p: &str) -> Self {
        Piece {
            color,
            moves: 0,
            piece_type: match p {
                "K" => King,
                "Q" => Queen,
                "R" => Rook,
                "B" => Bishop,
                "N" => Knight,
                _ => Pawn,
            },
        }
    }

    pub fn to_unicode_symbol(&self) -> char {
        match self.color {
            White => match self.piece_type {
                King => '♔',
                Queen => '♕',
                Rook => '♖',
                Bishop => '♗',
                Knight => '♘',
                Pawn => '♙',
            },
            Black => match self.piece_type {
                King => '♚',
                Queen => '♛',
                Rook => '♜',
                Bishop => '♝',
                Knight => '♞',
                Pawn => '♟',
            },
        }
    }
}

impl fmt::Display for Piece {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let piece_name = match self.piece_type {
            Rook => "rook",
            Bishop => "bishop",
            Knight => "knight",
            Pawn => "pawn",
            Queen => "queen",
            King => "king",
        };
        write!(f, "{} {}", self.color, piece_name)
    }
}

impl PartialEq for Piece {
    fn eq(&self, other: &Self) -> bool {
        self.color == other.color && self.piece_type == other.piece_type
    }
}

/// A Square in the board that can contain a [Piece]
///
/// A board is a collection of 64([BOARD_SIZE]) Squares. Each Square knows it's location on the board and comes with a
/// few convenience methods. See below.
///
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Square {
    pub piece: Option<Piece>,
    // Rank is a number between 1 and 8
    pub rank: usize,
    // File is a char between 'a' and 'h'
    pub file: char,
    // The zero-based row of this square
    pub row: usize,
    // The zero-based column of this square
    pub col: usize,
}

/// Represents a board square that must be highlighted by display routines
pub struct HighlightedSquare {
    /// row position of the square on the board (zero based)
    pub row: usize,
    /// column position of the square on the board (zero based)
    pub col: usize,
    /// The color of the related piece
    pub color: Color,
}

impl Square {
    /// A convenience helper to let you know if the square is empty.
    /// ```
    /// use ajedrez::Square;
    /// let s = Square {piece: None, rank: 1, file: 'a', row:0, col:0};
    /// assert!(s.is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.piece.is_none()
    }

    /// A convenience helper to let you know if the square is not empty.
    /// Note: Use `is()` If you want to know the actual piece contained in this square.
    /// ```
    /// use ajedrez::PieceType::Rook;
    /// use ajedrez::{Piece, Square};
    /// use ajedrez::Color::White;
    /// let s = Square {piece: Some(Piece::new(White, Rook)), rank: 1, file: 'a', row: 0, col:0};
    /// assert!(s.is_not_empty());
    /// ```
    pub fn is_not_empty(&self) -> bool {
        self.piece.is_some()
    }

    /// Check whether the current square has a piece of this type
    ///
    /// ```
    /// use ajedrez::PieceType::{King, Rook};
    /// use ajedrez::{Piece, Square};
    /// use ajedrez::Color::White;
    /// let s = Square {piece: Some(Piece::new(White, Rook)), rank: 1, file: 'a', row: 0, col:0};
    /// assert!(s.is(Rook));
    /// assert!(!s.is(King))
    /// ```
    pub fn is(&self, piece_type: PieceType) -> bool {
        self.piece.is_some() && self.piece.unwrap().piece_type == piece_type
    }

    /// Check whether the piece on the current square has not moved
    ///
    /// ```
    /// use ajedrez::PieceType::Rook;
    /// use ajedrez::{Piece, Square};
    /// use ajedrez::Color::White;
    /// let mut s = Square {
    ///     piece: Some(Piece{color: White, piece_type: Rook, moves:0}),
    ///     rank: 1,
    ///     file: 'a',
    ///     row: 0,
    ///     col:0
    /// };
    /// assert!(s.has_not_moved());
    /// s.piece.as_mut().unwrap().moves = 1;  // Simulate the piece was moved
    /// assert!(!s.has_not_moved());
    /// ```
    pub fn has_not_moved(&self) -> bool {
        self.piece.is_some() && self.piece.unwrap().moves == 0
    }

    /// Returns a FEN representation (a single char) of the contained piece,
    /// or a space (maybe not a very good idea ... IDK yet).
    ///
    /// ```
    /// use ajedrez::PieceType::Rook;
    /// use ajedrez::{Piece, Square};
    /// use ajedrez::Color::White;
    /// let s = Square {piece: Some(Piece::new(White, Rook)), rank: 1, file: 'a', row: 0, col:0};
    /// assert_eq!(s.as_fen(), 'R');
    /// ```
    pub fn as_fen(&self) -> char {
        match self.piece {
            Some(_) => self.piece.unwrap().as_fen(),
            None => ' ',
        }
    }
}

impl Default for ChessBoard {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.piece {
            None => write!(f, "-"),
            Some(_) => write!(f, "{}{}", self.rank, self.file),
        }
    }
}

/// The castling rights of a chess board as recorded by a FEN string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CastlingRights {
    pub white_kingside: bool,
    pub white_queenside: bool,
    pub black_kingside: bool,
    pub black_queenside: bool,
}

/// A structure that states the castling availability of a chess board.
pub struct CastlingStatus {
    /// White player can castle **kingside**
    pub white_kingside: bool,
    /// White player can castle **queenside**
    pub white_queenside: bool,
    /// Black player can castle **kingside**
    pub black_kingside: bool,
    /// White player can castle **queenside**
    pub black_queenside: bool,
    /// When true this means that there is a possibility of castling even if there are pieces in between the king and
    /// the rook
    pub check_empty_rows: bool,
}

#[derive(Clone)]
pub struct ChessBoard {
    squares: [[Square; BOARD_SIZE]; BOARD_SIZE],
    /// Active Color: The next field indicates whose turn it is to move. "w" means it is White's
    /// turn, and "b" means it is Black's turn.
    pub active_color: Color,
    /// Halfmoves counter: The number of halfmoves (or ply) since the last capture or pawn advance. This
    /// field is used for the fifty-move rule, which allows a player to claim a draw if no capture
    /// or pawn move has occurred in the last fifty moves.
    pub half_moves: u32,
    /// Fullmove Counter: This is a counter of the full moves in the game. It starts at 1 and
    /// increments after Black's move.
    pub full_moves: u32,
    /// En Passant Target Square: If there's a square where an en passant capture is possible, that
    /// square is noted here. It's recorded using algebraic notation (e.g., "e3").
    /// If there's no en passant target square, this is represented by a dash "-".
    pub passant_square: Option<Square>,
    /// Castling rights as provided by the FEN string. They are cleared as the
    /// relevant king/rook moves or is captured.
    pub castling_rights: CastlingRights,

    /// Highlight specific squares. Useful for printing. (Move later to a display layer?)
    pub highlighted: HashMap<(usize, usize), Color>,
}

/// Converts a chess rank to a zero-based index
pub fn rank_to_index(rank: usize) -> usize {
    match BOARD_SIZE_RANGE_1.contains(&rank) {
        true => BOARD_SIZE - rank,
        false => panic!("Rank must be a number between 1 and 8, you provided {rank}"),
    }
}

/// Converts a chess file to a zero-based index
fn c_file_to_index(file: &char) -> usize {
    match file {
        'a' => 0,
        'b' => 1,
        'c' => 2,
        'd' => 3,
        'e' => 4,
        'f' => 5,
        'g' => 6,
        'h' => 7,
        _ => panic!("File must be a letter between a and h, you provided {file}"),
    }
}

trait File2Index {
    fn file_to_zero_base_index(&self) -> Result<usize, String>;
}

impl File2Index for char {
    fn file_to_zero_base_index(&self) -> Result<usize, String> {
        match self {
            'a' => Ok(0),
            'b' => Ok(1),
            'c' => Ok(2),
            'd' => Ok(3),
            'e' => Ok(4),
            'f' => Ok(5),
            'g' => Ok(6),
            'h' => Ok(7),
            _ => Err(format!(
                "File must be a letter between a and h, you provided {}",
                self
            )),
        }
    }
}

impl File2Index for str {
    fn file_to_zero_base_index(&self) -> Result<usize, String> {
        self.chars()
            .next()
            .expect("File should have at least one character")
            .file_to_zero_base_index()
    }
}

/// Converts a position in algebraic notation into a tuple of 2 usize, suitable for indexing
/// squares/pieces on the `ChessBoard.squares`
///
pub fn pos_from_str(s: &str) -> Result<(usize, usize), ParseError> {
    let sb = s.as_bytes();
    if s.len() != 2 {
        return Err(ParseError::StringTooShort);
    }

    if !FILE_USIZE_RANGE.contains(&(sb[0] as usize)) {
        return Err(ParseError::InvalidPositionFile);
    }
    if !RANK_UNICODE_USIZE_RANGE.contains(&(sb[1] as usize)) {
        return Err(ParseError::InvalidPositionRank);
    }
    Ok((
        BOARD_SIZE - 1 - (sb[1] - RANK_BASE_U8) as usize,
        (sb[0] - FILE_BASE_U8) as usize,
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: (usize, usize),
    pub to: (usize, usize),
    pub castling: bool,
    pub promotion: Option<PieceType>,
}

impl Move {
    /// The most usual way to create a move.
    pub fn new(from: (usize, usize), to: (usize, usize)) -> Self {
        Move {
            from,
            to,
            castling: false,
            promotion: None,
        }
    }

    /// Creates a pawn promotion move.
    pub fn new_promotion(from: (usize, usize), to: (usize, usize), promotion: PieceType) -> Self {
        Move {
            from,
            to,
            castling: false,
            promotion: Some(promotion),
        }
    }
}

#[derive(Copy, Clone, PartialEq)]
pub enum ChessMove {
    Simple,
    CastleKingside,
    CastleQueenside,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ChessMoveError {
    OutOfBounds,
    StartPieceMissing,
    CastlingForbidden,
    WrongPieceColor,
    TooManyPossibleMoves,
    InvalidMove,
    InvalidPromotion,
}

impl FromStr for Move {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let sb = s.as_bytes();
        if s.len() != 4 {
            return Err(ParseError::StringTooShort);
        }

        if !FILE_USIZE_RANGE.contains(&(sb[0] as usize))
            || !FILE_USIZE_RANGE.contains(&(sb[2] as usize))
        {
            return Err(ParseError::InvalidPositionFile);
        }
        if !RANK_UNICODE_USIZE_RANGE.contains(&(sb[1] as usize))
            || !RANK_UNICODE_USIZE_RANGE.contains(&(sb[3] as usize))
        {
            return Err(ParseError::InvalidPositionRank);
        }

        let mov = Move {
            from: (
                BOARD_SIZE - 1 - (sb[1] - RANK_BASE_U8) as usize,
                (sb[0] - FILE_BASE_U8) as usize,
            ),
            to: (
                BOARD_SIZE - 1 - (sb[3] - RANK_BASE_U8) as usize,
                (sb[2] - FILE_BASE_U8) as usize,
            ),
            castling: false,
            promotion: None,
        };
        if mov.from == mov.to {
            return Err(ParseError::UselessMove);
        }
        Ok(mov)
    }
}

impl ChessBoard {
    pub fn new() -> Self {
        let mut squares = [[Square::default(); BOARD_SIZE]; BOARD_SIZE];
        // Each square obj knows its location (row 0 is rank 8, row 7 is rank 1)
        for row in BOARD_SIZE_RANGE_0 {
            let rank = BOARD_SIZE - row;
            for (col, file) in FILE_CHAR_RANGE.enumerate() {
                squares[row][col] = Square {
                    piece: None,
                    rank,
                    file,
                    row,
                    col,
                };
            }
        }
        ChessBoard {
            squares,
            active_color: Color::White,
            full_moves: 0,
            half_moves: 0,
            passant_square: None,
            castling_rights: CastlingRights::default(),
            highlighted: HashMap::new(),
        }
    }

    pub fn set_piece(
        &mut self,
        rank: usize,
        file: &char,
        color: Color,
        piece_type: PieceType,
    ) -> &mut ChessBoard {
        let index_rank = rank_to_index(rank);
        let index_file = c_file_to_index(file);
        self.set_piece_0(index_rank, index_file, Some(Piece::new(color, piece_type)))
    }

    /// Sets the piece at the specified square using zero-based-index row and col
    /// This method call can be chained like this:
    ///
    /// ```ignore
    /// board.set_piece(...)
    ///    .set_piece(...)
    ///     .set_piece(...);
    /// ```
    pub fn set_piece_0(&mut self, row: usize, col: usize, piece: Option<Piece>) -> &mut ChessBoard {
        self.squares[row][col].piece = piece;
        self.sync_castling_right_for_square(row, col, piece);
        self
    }

    fn sync_castling_right_for_square(&mut self, row: usize, col: usize, piece: Option<Piece>) {
        let unmoved = piece.is_some_and(|p| p.moves == 0);
        match (row, col) {
            (7, 4) => {
                let has_king =
                    unmoved && piece.is_some_and(|p| p.color == White && p.piece_type == King);
                self.castling_rights.white_kingside = has_king;
                self.castling_rights.white_queenside = has_king;
            }
            (0, 4) => {
                let has_king =
                    unmoved && piece.is_some_and(|p| p.color == Black && p.piece_type == King);
                self.castling_rights.black_kingside = has_king;
                self.castling_rights.black_queenside = has_king;
            }
            (7, 0) => {
                self.castling_rights.white_queenside =
                    unmoved && piece.is_some_and(|p| p.color == White && p.piece_type == Rook);
            }
            (7, 7) => {
                self.castling_rights.white_kingside =
                    unmoved && piece.is_some_and(|p| p.color == White && p.piece_type == Rook);
            }
            (0, 0) => {
                self.castling_rights.black_queenside =
                    unmoved && piece.is_some_and(|p| p.color == Black && p.piece_type == Rook);
            }
            (0, 7) => {
                self.castling_rights.black_kingside =
                    unmoved && piece.is_some_and(|p| p.color == Black && p.piece_type == Rook);
            }
            _ => {}
        }
    }

    fn revoke_castling_rights_for_square(&mut self, position: (usize, usize)) {
        match position {
            (7, 4) => {
                self.castling_rights.white_kingside = false;
                self.castling_rights.white_queenside = false;
            }
            (0, 4) => {
                self.castling_rights.black_kingside = false;
                self.castling_rights.black_queenside = false;
            }
            (7, 0) => self.castling_rights.white_queenside = false,
            (7, 7) => self.castling_rights.white_kingside = false,
            (0, 0) => self.castling_rights.black_queenside = false,
            (0, 7) => self.castling_rights.black_kingside = false,
            _ => {}
        }
    }

    /// Gets the piece at the specified square using zero-based-index row and col
    pub fn get_piece_0(&self, row: usize, col: usize) -> Option<Piece> {
        self.squares[row][col].piece
    }

    /// Gets the piece at the specified square using algebraic notation
    pub fn get_piece_a(&self, coordinate: &str) -> Option<Piece> {
        match coordinate {
            // File a
            "a1" => self.squares[7][0].piece,
            "a2" => self.squares[6][0].piece,
            "a3" => self.squares[5][0].piece,
            "a4" => self.squares[4][0].piece,
            "a5" => self.squares[3][0].piece,
            "a6" => self.squares[2][0].piece,
            "a7" => self.squares[1][0].piece,
            "a8" => self.squares[0][0].piece,
            // file b
            "b1" => self.squares[7][1].piece,
            "b2" => self.squares[6][1].piece,
            "b3" => self.squares[5][1].piece,
            "b4" => self.squares[4][1].piece,
            "b5" => self.squares[3][1].piece,
            "b6" => self.squares[2][1].piece,
            "b7" => self.squares[1][1].piece,
            "b8" => self.squares[0][1].piece,
            // File c
            "c1" => self.squares[7][2].piece,
            "c2" => self.squares[6][2].piece,
            "c3" => self.squares[5][2].piece,
            "c4" => self.squares[4][2].piece,
            "c5" => self.squares[3][2].piece,
            "c6" => self.squares[2][2].piece,
            "c7" => self.squares[1][2].piece,
            "c8" => self.squares[0][2].piece,
            // File d
            "d1" => self.squares[7][3].piece,
            "d2" => self.squares[6][3].piece,
            "d3" => self.squares[5][3].piece,
            "d4" => self.squares[4][3].piece,
            "d5" => self.squares[3][3].piece,
            "d6" => self.squares[2][3].piece,
            "d7" => self.squares[1][3].piece,
            "d8" => self.squares[0][3].piece,
            // File e
            "e1" => self.squares[7][4].piece,
            "e2" => self.squares[6][4].piece,
            "e3" => self.squares[5][4].piece,
            "e4" => self.squares[4][4].piece,
            "e5" => self.squares[3][4].piece,
            "e6" => self.squares[2][4].piece,
            "e7" => self.squares[1][4].piece,
            "e8" => self.squares[0][4].piece,
            // File F
            "f1" => self.squares[7][5].piece,
            "f2" => self.squares[6][5].piece,
            "f3" => self.squares[5][5].piece,
            "f4" => self.squares[4][5].piece,
            "f5" => self.squares[3][5].piece,
            "f6" => self.squares[2][5].piece,
            "f7" => self.squares[1][5].piece,
            "f8" => self.squares[0][5].piece,
            // File h
            "g1" => self.squares[7][6].piece,
            "g2" => self.squares[6][6].piece,
            "g3" => self.squares[5][6].piece,
            "g4" => self.squares[4][6].piece,
            "g5" => self.squares[3][6].piece,
            "g6" => self.squares[2][6].piece,
            "g7" => self.squares[1][6].piece,
            "g8" => self.squares[0][6].piece,
            // File h
            "h1" => self.squares[7][7].piece,
            "h2" => self.squares[6][7].piece,
            "h3" => self.squares[5][7].piece,
            "h4" => self.squares[4][7].piece,
            "h5" => self.squares[3][7].piece,
            "h6" => self.squares[2][7].piece,
            "h7" => self.squares[1][7].piece,
            "h8" => self.squares[0][7].piece,
            _ => None,
        }
    }

    pub fn get_square_a(&self, coordinate: &str) -> Option<Square> {
        match coordinate {
            // File a
            "a1" => Some(self.squares[7][0]),
            "a2" => Some(self.squares[6][0]),
            "a3" => Some(self.squares[5][0]),
            "a4" => Some(self.squares[4][0]),
            "a5" => Some(self.squares[3][0]),
            "a6" => Some(self.squares[2][0]),
            "a7" => Some(self.squares[1][0]),
            "a8" => Some(self.squares[0][0]),
            // file b
            "b1" => Some(self.squares[7][1]),
            "b2" => Some(self.squares[6][1]),
            "b3" => Some(self.squares[5][1]),
            "b4" => Some(self.squares[4][1]),
            "b5" => Some(self.squares[3][1]),
            "b6" => Some(self.squares[2][1]),
            "b7" => Some(self.squares[1][1]),
            "b8" => Some(self.squares[0][1]),
            // File c
            "c1" => Some(self.squares[7][2]),
            "c2" => Some(self.squares[6][2]),
            "c3" => Some(self.squares[5][2]),
            "c4" => Some(self.squares[4][2]),
            "c5" => Some(self.squares[3][2]),
            "c6" => Some(self.squares[2][2]),
            "c7" => Some(self.squares[1][2]),
            "c8" => Some(self.squares[0][2]),
            // File d
            "d1" => Some(self.squares[7][3]),
            "d2" => Some(self.squares[6][3]),
            "d3" => Some(self.squares[5][3]),
            "d4" => Some(self.squares[4][3]),
            "d5" => Some(self.squares[3][3]),
            "d6" => Some(self.squares[2][3]),
            "d7" => Some(self.squares[1][3]),
            "d8" => Some(self.squares[0][3]),
            // File e
            "e1" => Some(self.squares[7][4]),
            "e2" => Some(self.squares[6][4]),
            "e3" => Some(self.squares[5][4]),
            "e4" => Some(self.squares[4][4]),
            "e5" => Some(self.squares[3][4]),
            "e6" => Some(self.squares[2][4]),
            "e7" => Some(self.squares[1][4]),
            "e8" => Some(self.squares[0][4]),
            // File f
            "f1" => Some(self.squares[7][5]),
            "f2" => Some(self.squares[6][5]),
            "f3" => Some(self.squares[5][5]),
            "f4" => Some(self.squares[4][5]),
            "f5" => Some(self.squares[3][5]),
            "f6" => Some(self.squares[2][5]),
            "f7" => Some(self.squares[1][5]),
            "f8" => Some(self.squares[0][5]),
            // File g
            "g1" => Some(self.squares[7][6]),
            "g2" => Some(self.squares[6][6]),
            "g3" => Some(self.squares[5][6]),
            "g4" => Some(self.squares[4][6]),
            "g5" => Some(self.squares[3][6]),
            "g6" => Some(self.squares[2][6]),
            "g7" => Some(self.squares[1][6]),
            "g8" => Some(self.squares[0][6]),
            // File h
            "h1" => Some(self.squares[7][7]),
            "h2" => Some(self.squares[6][7]),
            "h3" => Some(self.squares[5][7]),
            "h4" => Some(self.squares[4][7]),
            "h5" => Some(self.squares[3][7]),
            "h6" => Some(self.squares[2][7]),
            "h7" => Some(self.squares[1][7]),
            "h8" => Some(self.squares[0][7]),
            _ => None,
        }
    }

    // This indicates the castling rights for both White and Black. It uses the following characters:
    // "K" if White can castle kingside.
    // "Q" if White can castle queenside.
    // "k" if Black can castle kingside.
    // "q" if Black can castle queenside.
    // A dash "-" indicates that neither side can castle.
    // Examples:
    // "KQkq"  indicates that both sides can castle on both sides.
    // "-" Neither side can castle
    pub fn get_castling(&self, check_empty_rows: bool) -> CastlingStatus {
        CastlingStatus {
            white_kingside: self.can_castle(White, ChessMove::CastleKingside, check_empty_rows),
            white_queenside: self.can_castle(White, ChessMove::CastleQueenside, check_empty_rows),
            black_kingside: self.can_castle(Black, ChessMove::CastleKingside, check_empty_rows),
            black_queenside: self.can_castle(Black, ChessMove::CastleQueenside, check_empty_rows),
            check_empty_rows,
        }
    }

    pub fn get_castling_as_string(&self) -> String {
        let mut s = String::new();
        if self.castling_rights.white_kingside {
            s.push('K');
        }
        if self.castling_rights.white_queenside {
            s.push('Q');
        }
        if self.castling_rights.black_kingside {
            s.push('k');
        }
        if self.castling_rights.black_queenside {
            s.push('q');
        }
        if s.is_empty() {
            s.push('-');
        }
        s
    }

    /// Returns an ascii-art like string representation of the current state of the board.
    pub fn as_str(&self) -> String {
        let mut b = String::from("");
        b.push_str("    a   b   c   d   e   f   g   h\n");
        b.push_str("  ┌───┬───┬───┬───┬───┬───┬───┬───┐\n");
        for row in BOARD_SIZE_RANGE_0 {
            b.push_str(&format!("{} │", row));
            for col in BOARD_SIZE_RANGE_0 {
                let token = match self.squares[row][col].piece {
                    Some(piece) => {
                        #[cfg(feature = "color")]
                        {
                            if piece.color == White {
                                piece.to_unicode_symbol().to_string().yellow().to_string()
                            } else {
                                piece.to_unicode_symbol().to_string().blue().to_string()
                            }
                        }
                        #[cfg(not(feature = "color"))]
                        {
                            piece.to_unicode_symbol().to_string()
                        }
                    }
                    None => "·".to_string(),
                };
                if self.highlighted.contains_key(&(row, col)) {
                    #[cfg(feature = "color")]
                    {
                        let colored_token = match self.squares[row][col].piece {
                            Some(piece) => {
                                if piece.color == White {
                                    piece.to_unicode_symbol().to_string().yellow()
                                } else {
                                    piece.to_unicode_symbol().to_string().blue()
                                }
                            }
                            None => "·".to_string().into(),
                        };
                        if self.highlighted.get(&(row, col)).unwrap() == &White {
                            b.push_str(&format!(" {} │", colored_token.black().on_yellow()));
                        } else {
                            b.push_str(&format!(" {} │", colored_token.black().on_blue()));
                        }
                    }
                    #[cfg(not(feature = "color"))]
                    {
                        // No ANSI highlighting when color feature is disabled.
                        b.push_str(&format!(" {} │", token));
                    }
                } else {
                    b.push_str(&format!(" {} │", token));
                };
            }
            b.push_str(&format!(" {}\n", BOARD_SIZE - row));
            if row < 7 {
                b.push_str("  ├───┼───┼───┼───┼───┼───┼───┼───┤\n")
            }
        }
        b.push_str("  └───┴───┴───┴───┴───┴───┴───┴───┘\n");
        b.push_str("    0   1   2   3   4   5   6   7\n");
        b
    }
    fn push_pawn_move(
        moves: &mut Vec<Move>,
        from: (usize, usize),
        to: (usize, usize),
        promotion_row: usize,
    ) {
        if to.0 == promotion_row {
            for promotion in [Queen, Rook, Bishop, Knight] {
                moves.push(Move {
                    from,
                    to,
                    castling: false,
                    promotion: Some(promotion),
                });
            }
        } else {
            moves.push(Move {
                from,
                to,
                castling: false,
                promotion: None,
            });
        }
    }

    fn is_en_passant_target(&self, position: (usize, usize)) -> bool {
        self.passant_square
            .is_some_and(|sq| (sq.row, sq.col) == position)
    }

    fn has_enemy_pawn_for_en_passant(
        &self,
        from: (usize, usize),
        capture_col: usize,
        pawn_color: Color,
    ) -> bool {
        self.squares[from.0][capture_col]
            .piece
            .is_some_and(|p| p.piece_type == Pawn && p.color == pawn_color.inverse())
    }

    // Moves system
    pub fn generate_intrinsic_pawn_moves(&self, position: (usize, usize)) -> Vec<Move> {
        let mut moves = Vec::new();
        let (x, y) = position;
        if x >= BOARD_SIZE || y >= BOARD_SIZE {
            return moves;
        }

        // Get the pawn at the current position
        let pawn = match self.squares[x][y].piece {
            Some(p) => p,
            None => return moves, // No pawn, so no moves.
        };

        // Ensure that the piece is a pawn
        if pawn.piece_type != PieceType::Pawn {
            return moves; // Not a pawn, so no moves.
        }

        // Determine the direction depending on the pawn's color
        let direction: isize = if pawn.color == Color::White { -1 } else { 1 };
        let promotion_row = if pawn.color == Color::White { 0 } else { 7 };

        // Can only move forward within the RANK range
        let fwd_i = x as isize + direction;
        if fwd_i >= 0 && (fwd_i as usize) < BOARD_SIZE {
            let fwd = fwd_i as usize;
            if self.squares[fwd][y].is_empty() {
                Self::push_pawn_move(&mut moves, position, (fwd, y), promotion_row);
            }

            // Capture diagonally to the left (including the a-file)
            if y > 0 {
                let left = y - 1;
                match self.squares[fwd][left].piece {
                    Some(target) if target.color != pawn.color => {
                        Self::push_pawn_move(&mut moves, position, (fwd, left), promotion_row);
                    }
                    Some(_) => {}
                    None => {
                        if self.is_en_passant_target((fwd, left))
                            && self.has_enemy_pawn_for_en_passant(position, left, pawn.color)
                        {
                            moves.push(Move {
                                from: position,
                                to: (fwd, left),
                                castling: false,
                                promotion: None,
                            });
                        }
                    }
                }
            }

            // Capture diagonally to the right except for last file/column
            let right = y + 1;
            if right < BOARD_SIZE {
                match self.squares[fwd][right].piece {
                    Some(target) if target.color != pawn.color => {
                        Self::push_pawn_move(&mut moves, position, (fwd, right), promotion_row);
                    }
                    Some(_) => {}
                    None => {
                        if self.is_en_passant_target((fwd, right))
                            && self.has_enemy_pawn_for_en_passant(position, right, pawn.color)
                        {
                            moves.push(Move {
                                from: position,
                                to: (fwd, right),
                                castling: false,
                                promotion: None,
                            });
                        }
                    }
                }
            }
        }

        // Initial two-square move: the pawn must be unmoved and both the
        // intermediate and destination squares must be empty.
        let initial_position = match pawn.color {
            Color::White => x == 6,
            Color::Black => x == 1,
        };
        if initial_position && pawn.moves == 0 {
            let one = (x as isize + direction) as usize;
            let two = (x as isize + 2 * direction) as usize;
            if one < BOARD_SIZE
                && two < BOARD_SIZE
                && self.squares[one][y].is_empty()
                && self.squares[two][y].is_empty()
            {
                moves.push(Move {
                    from: position,
                    to: (two, y),
                    castling: false,
                    promotion: None,
                });
            }
        }

        moves
    }

    pub fn generate_intrinsic_knight_moves(&self, position: (usize, usize)) -> Vec<Move> {
        let (x, y) = position;
        let mut moves = Vec::new();

        // Get the knight at the current position
        let knight = match self.squares[x][y].piece {
            Some(p) => p,
            None => return moves, // No knight, so no moves.
        };

        // Ensure that the piece is a knight
        if knight.piece_type != PieceType::Knight {
            return moves; // Not a knight, so no moves.
        }

        let knight_moves = [
            (1, 2),
            (2, 1), // Moves to the right and up
            (-1, 2),
            (-2, 1), // Moves to the left and up
            (1, -2),
            (2, -1), // Moves to the right and down
            (-1, -2),
            (-2, -1), // Moves to the left and down
        ];

        for &(dx, dy) in knight_moves.iter() {
            let new_x = x as isize + dx;
            let new_y = y as isize + dy;

            // Verify the move is within the bounds of the board
            if !(new_x >= 0
                && new_x < BOARD_SIZE as isize
                && new_y >= 0
                && new_y < BOARD_SIZE as isize)
            {
                continue;
            }

            // Verify that the square is either empty or occupied by an opponent's piece
            let dest_square: Square = self.squares[new_x as usize][new_y as usize];
            if dest_square.is_empty() || dest_square.piece.unwrap().color != knight.color {
                moves.push(Move {
                    from: position,
                    to: (new_x as usize, new_y as usize),
                    castling: false,
                    promotion: None,
                });
            }
        }

        moves
    }

    pub fn generate_intrinsic_bishop_moves(&self, position: (usize, usize)) -> Vec<Move> {
        let mut moves = Vec::new();
        // Get the bishop at the current position
        let bishop = match self.squares[position.0][position.1].piece {
            Some(p) => p,
            None => return moves, // No bishop, so no moves.
        };

        // Ensure that the piece is a bishop
        if bishop.piece_type != PieceType::Bishop {
            return moves; // Not a bishop, so no moves.
        }

        // Diagonal offsets
        let directions = [(-1, -1), (-1, 1), (1, -1), (1, 1)];

        // Iterate in all diagonal directions
        for &(dx, dy) in &directions {
            let (mut x, mut y) = position;

            loop {
                x = (x as isize).wrapping_add(dx) as usize;
                y = (y as isize).wrapping_add(dy) as usize;

                // Break the loop if the move is off the board
                if x >= BOARD_SIZE || y >= BOARD_SIZE {
                    break;
                }

                let current_position = (x, y);

                match self.squares[x][y].piece {
                    Some(piece) => {
                        // If there's a piece of the opposite color, it can be captured
                        if piece.color != bishop.color {
                            moves.push(Move {
                                from: position,
                                to: current_position,
                                castling: false,
                                promotion: None,
                            });
                        }
                        break; // Stop moving in this direction whether a piece was captured or it's blocked
                    }
                    None => {
                        // If the square is empty, it's a valid move
                        moves.push(Move {
                            from: position,
                            to: current_position,
                            castling: false,
                            promotion: None,
                        });
                    }
                }
            }
        }

        moves
    }

    pub fn generate_intrinsic_rook_moves(&self, position: (usize, usize)) -> Vec<Move> {
        let (mut x, mut y) = position;
        let mut moves = Vec::new();

        // Get the rook at the current position
        let rook = match self.squares[x][y].piece {
            Some(p) => p,
            None => return moves, // No rook, so no moves.
        };

        // Ensure that the piece is a rook
        if rook.piece_type != PieceType::Rook {
            return moves; // Not a rook, so no moves.
        }

        // Define the four possible directions in which a rook can move: up, down, left, right
        let directions = [(-1, 0), (1, 0), (0, -1), (0, 1)];

        for &(dx, dy) in &directions {
            (x, y) = position;
            loop {
                x = (x as isize).wrapping_add(dx) as usize;
                y = (y as isize).wrapping_add(dy) as usize;

                // Stop the loop if the new position is off the board
                if x >= BOARD_SIZE || y >= BOARD_SIZE {
                    break;
                }

                match self.squares[x][y].piece {
                    Some(piece) => {
                        // If there's a piece of the opposite color, it can be captured
                        if piece.color != rook.color {
                            moves.push(Move {
                                from: position,
                                to: (x, y),
                                castling: false,
                                promotion: None,
                            });
                        }
                        // Whether it's a capture or not, the rook can't move past this piece
                        break;
                    }
                    None => {
                        // Add the move to the list if the square is empty
                        moves.push(Move {
                            from: position,
                            to: (x, y),
                            castling: false,
                            promotion: None,
                        });
                    }
                }
            }
        }

        moves
    }

    /// This function generates the King's moves with 3 constraints: Chess board boundaries,
    /// piece color/capture, and empty squares.
    pub fn generate_intrinsic_king_moves(&self, position: (usize, usize)) -> Vec<Move> {
        let mut moves = Vec::new();
        let king = match self.squares[position.0][position.1].piece {
            Some(p) => p,
            None => return moves, // No king, so no moves.
        };

        // Ensure that the piece is a king
        if king.piece_type != PieceType::King {
            return moves; // Not a king, so no moves.
        }

        // The king cannot
        // Offsets for the eight possible moves a king can make
        let move_offsets = [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ];

        for &(dx, dy) in &move_offsets {
            let new_x = position.0 as isize + dx;
            let new_y = position.1 as isize + dy;

            // Ensure the new coordinates are within the board boundaries
            if new_x >= 0
                && new_x < BOARD_SIZE as isize
                && new_y >= 0
                && new_y < BOARD_SIZE as isize
            {
                match self.squares[new_x as usize][new_y as usize].piece {
                    Some(piece) => {
                        // If the square is occupied by an opponent's piece, it's a capture move
                        if piece.color != king.color {
                            moves.push(Move {
                                from: position,
                                to: (new_x as usize, new_y as usize),
                                castling: false,
                                promotion: None,
                            });
                        }
                        // Otherwise, the king cannot move into a square occupied by an allied piece
                    }
                    None => {
                        // If the square is unoccupied, it's a valid move
                        moves.push(Move {
                            from: position,
                            to: (new_x as usize, new_y as usize),
                            castling: false,
                            promotion: None,
                        });
                    }
                }
            }
        }

        // Castling could be added here if you are checking board state, i.e., whether rooks and king
        // have moved, and if there is a clear path for castling.

        moves
    }

    pub fn generate_intrinsic_queen_moves(&self, position: (usize, usize)) -> Vec<Move> {
        let mut moves = Vec::new();

        let queen = match self.squares[position.0][position.1].piece {
            Some(p) => p,
            None => return moves, // No queen, so no moves.
        };

        // Ensure that the piece is a queen
        if queen.piece_type != PieceType::Queen {
            return moves; // Not a queen, so no moves.
        }

        // Directions combining both rook and bishop moves (horizontal, vertical, diagonal)
        let directions = [
            // Horizontal and vertical like a rook
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
            // Diagonals like a bishop
            (-1, -1),
            (-1, 1),
            (1, -1),
            (1, 1),
        ];

        for &(dx, dy) in directions.iter() {
            let (mut x, mut y) = position;

            loop {
                x = (x as isize).wrapping_add(dx) as usize;
                y = (y as isize).wrapping_add(dy) as usize;

                // Break loop if out of bounds
                if x >= BOARD_SIZE || y >= BOARD_SIZE {
                    break;
                }

                match self.squares[x][y].piece {
                    Some(piece) => {
                        // If a piece is found on the path
                        if piece.color != queen.color {
                            // If the piece is of opposite color, it can be captured
                            moves.push(Move {
                                from: position,
                                to: (x, y),
                                castling: false,
                                promotion: None,
                            });
                        }
                        // Since a piece is on this square, the queen cannot move past; break the loop
                        break;
                    }
                    None => {
                        // No piece on the square, the queen can move here
                        moves.push(Move {
                            from: position,
                            to: (x, y),
                            castling: false,
                            promotion: None,
                        });
                    }
                }
            }
        }

        moves
    }

    /// Generates the set of possible moves for a given position with the most basic constraints.
    pub fn generate_intrinsic_moves(&self, position: (usize, usize)) -> Vec<Move> {
        if position.0 >= BOARD_SIZE || position.1 >= BOARD_SIZE {
            return Vec::new();
        }
        match self.squares[position.0][position.1].piece {
            Some(piece) => match piece.piece_type {
                Pawn => self.generate_intrinsic_pawn_moves(position),
                Knight => self.generate_intrinsic_knight_moves(position),
                Bishop => self.generate_intrinsic_bishop_moves(position),
                Rook => self.generate_intrinsic_rook_moves(position),
                King => self.generate_intrinsic_king_moves(position),
                Queen => self.generate_intrinsic_queen_moves(position),
            },
            None => Vec::new(),
        }
    }

    pub fn infer_move(&self, to_position: (usize, usize), piece_type: PieceType) -> Option<Move> {
        // Loop over all squares of the board to find opponent pieces
        for i in 0..BOARD_SIZE {
            for j in 0..BOARD_SIZE {
                if let Some(piece) = self.squares[i][j].piece {
                    if piece.color == self.active_color && piece.piece_type == piece_type {
                        // Generate moves for this piece
                        for m in self.generate_intrinsic_moves((i, j)) {
                            if m.to == to_position {
                                return Some(m);
                            }
                        }
                    }
                }
            }
        }
        None
    }

    /// Returns true if `position` is attacked by any piece of `by_color`.
    ///
    /// This uses real attack geometry (for example, pawns only attack
    /// diagonally) and is used for check detection and castling legality.
    pub fn is_square_attacked(&self, position: (usize, usize), by_color: Color) -> bool {
        let (row, col) = position;
        if row >= BOARD_SIZE || col >= BOARD_SIZE {
            return false;
        }

        // Pawn attacks: look one row behind the target from the attacker's
        // perspective.
        let pawn_row = match by_color {
            White => row as isize + 1,
            Black => row as isize - 1,
        };
        if pawn_row >= 0 && (pawn_row as usize) < BOARD_SIZE {
            for dc in [-1isize, 1] {
                let pawn_col = col as isize + dc;
                if pawn_col >= 0 && (pawn_col as usize) < BOARD_SIZE {
                    if let Some(piece) = self.squares[pawn_row as usize][pawn_col as usize].piece {
                        if piece.color == by_color && piece.piece_type == Pawn {
                            return true;
                        }
                    }
                }
            }
        }

        // Knight attacks.
        for (dr, dc) in [
            (-2isize, -1isize),
            (-2, 1),
            (-1, -2),
            (-1, 2),
            (1, -2),
            (1, 2),
            (2, -1),
            (2, 1),
        ] {
            let r = row as isize + dr;
            let c = col as isize + dc;
            if r >= 0 && (r as usize) < BOARD_SIZE && c >= 0 && (c as usize) < BOARD_SIZE {
                if let Some(piece) = self.squares[r as usize][c as usize].piece {
                    if piece.color == by_color && piece.piece_type == Knight {
                        return true;
                    }
                }
            }
        }

        // King attacks.
        for dr in -1isize..=1 {
            for dc in -1isize..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let r = row as isize + dr;
                let c = col as isize + dc;
                if r >= 0 && (r as usize) < BOARD_SIZE && c >= 0 && (c as usize) < BOARD_SIZE {
                    if let Some(piece) = self.squares[r as usize][c as usize].piece {
                        if piece.color == by_color && piece.piece_type == King {
                            return true;
                        }
                    }
                }
            }
        }

        // Orthogonal sliding attacks (rook/queen).
        for (dr, dc) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
            let mut r = row as isize + dr;
            let mut c = col as isize + dc;
            while r >= 0 && (r as usize) < BOARD_SIZE && c >= 0 && (c as usize) < BOARD_SIZE {
                if let Some(piece) = self.squares[r as usize][c as usize].piece {
                    if piece.color == by_color
                        && (piece.piece_type == Rook || piece.piece_type == Queen)
                    {
                        return true;
                    }
                    break;
                }
                r += dr;
                c += dc;
            }
        }

        // Diagonal sliding attacks (bishop/queen).
        for (dr, dc) in [(-1isize, -1isize), (-1, 1), (1, -1), (1, 1)] {
            let mut r = row as isize + dr;
            let mut c = col as isize + dc;
            while r >= 0 && (r as usize) < BOARD_SIZE && c >= 0 && (c as usize) < BOARD_SIZE {
                if let Some(piece) = self.squares[r as usize][c as usize].piece {
                    if piece.color == by_color
                        && (piece.piece_type == Bishop || piece.piece_type == Queen)
                    {
                        return true;
                    }
                    break;
                }
                r += dr;
                c += dc;
            }
        }

        false
    }

    /// Returns a set of all targeted squares by all the pieces of the provided color
    pub fn targeted_squares(&self, color: Color) -> BTreeSet<(usize, usize)> {
        let mut squares = BTreeSet::new();
        for i in 0..BOARD_SIZE {
            for j in 0..BOARD_SIZE {
                if self.is_square_attacked((i, j), color) {
                    squares.insert((i, j));
                }
            }
        }
        squares
    }

    pub fn find_pieces(&self, piece_type: PieceType, color: Color) -> Vec<&Square> {
        let mut squares: Vec<&Square> = Vec::new();
        for row in &self.squares {
            for square in row {
                if let Some(piece) = square.piece {
                    if piece.color == color && piece.piece_type == piece_type {
                        squares.push(square);
                    }
                }
            }
        }
        squares
    }

    pub fn find_king(&self, king_color: Color) -> Option<(i32, i32)> {
        // Find the king's position
        for (i, row) in self.squares.iter().enumerate() {
            for (j, square) in row.iter().enumerate() {
                if let Some(piece) = square.piece {
                    if piece.color == king_color && piece.piece_type == PieceType::King {
                        return Some((i as i32, j as i32));
                    }
                }
            }
        }
        None
    }

    /// Generates all legal moves for the piece at `position`, filtering out
    /// pseudo-legal moves that would leave the mover's king in check.
    pub fn generate_legal_moves(&self, position: (usize, usize)) -> Vec<Move> {
        let piece = match self.get_piece_0(position.0, position.1) {
            Some(piece) => piece,
            None => return Vec::new(),
        };

        let mut candidates = self.generate_intrinsic_moves(position);
        if piece.piece_type == King {
            if self.can_castle(piece.color, ChessMove::CastleKingside, true) {
                candidates.push(Move {
                    from: position,
                    to: (position.0, 6),
                    castling: true,
                    promotion: None,
                });
            }
            if self.can_castle(piece.color, ChessMove::CastleQueenside, true) {
                candidates.push(Move {
                    from: position,
                    to: (position.0, 2),
                    castling: true,
                    promotion: None,
                });
            }
        }

        candidates
            .into_iter()
            .filter(|mov| self.is_move_king_safe(mov))
            .collect()
    }

    fn is_move_king_safe(&self, mov: &Move) -> bool {
        if mov.castling {
            // Castling legality (including squares passed through/landing on)
            // is validated by `can_castle`.
            return true;
        }
        let moving_piece = match self.get_piece_0(mov.from.0, mov.from.1) {
            Some(piece) => piece,
            None => return false,
        };
        let mut simulated = self.clone();
        simulated.apply_move_unchecked(*mov);
        match simulated.find_king(moving_piece.color) {
            Some((row, col)) => !simulated
                .is_square_attacked((row as usize, col as usize), moving_piece.color.inverse()),
            None => true,
        }
    }

    /// Generates a set of King moves, i.e. intrinsic moves minus the squares where the king can be
    /// captured. If the resulting set is empty, we can conclude the king is in full check mate and
    /// the game is over.
    pub fn generate_constrained_king_moves(&mut self, position: (usize, usize)) -> Vec<Move> {
        if self
            .get_piece_0(position.0, position.1)
            .is_some_and(|piece| piece.piece_type == PieceType::King)
        {
            self.generate_legal_moves(position)
        } else {
            Vec::new()
        }
    }

    /// A function that determines if the king is in check at the current position
    pub fn is_king_in_check(&self, position: (usize, usize)) -> bool {
        if let Some(king) = self.get_piece_0(position.0, position.1) {
            if king.piece_type == PieceType::King {
                return self.is_square_attacked(position, king.color.inverse());
            }
        }
        false
    }

    fn find_matching_legal_move(&self, mov: Move) -> Option<Move> {
        for candidate in self.generate_legal_moves(mov.from) {
            if candidate.to != mov.to {
                continue;
            }
            if mov.castling && !candidate.castling {
                continue;
            }
            match (candidate.promotion, mov.promotion) {
                (Some(candidate_promotion), Some(requested)) => {
                    if candidate_promotion != requested {
                        continue;
                    }
                }
                (Some(candidate_promotion), None) => {
                    if candidate_promotion != Queen {
                        continue;
                    }
                }
                (None, Some(_)) => continue,
                (None, None) => {}
            }
            return Some(candidate);
        }
        None
    }

    /// Applies a move without verifying its legality. Used after validation and
    /// on cloned boards when checking whether a move leaves the king in check.
    fn apply_move_unchecked(&mut self, mov: Move) -> String {
        let (from_x, from_y) = mov.from;
        let (to_x, to_y) = mov.to;
        let moving_piece = self.squares[from_x][from_y].piece.unwrap();
        let is_en_passant_capture = moving_piece.piece_type == Pawn
            && from_y != to_y
            && self.squares[to_x][to_y].is_empty();
        let captured_piece = if is_en_passant_capture {
            self.squares[from_x][to_y].piece
        } else {
            self.squares[to_x][to_y].piece
        };

        let mut action_str = if let Some(captured) = captured_piece {
            if is_en_passant_capture {
                format!(
                    "{:?} at ({}, {}) captures {:?} at ({}, {}) en passant",
                    moving_piece.piece_type, from_x, from_y, captured.piece_type, from_x, to_y
                )
            } else {
                format!(
                    "{:?} at ({}, {}) captures {:?} at ({}, {})",
                    moving_piece.piece_type, from_x, from_y, captured.piece_type, to_x, to_y
                )
            }
        } else {
            format!(
                "{:?} at ({}, {}) moves to ({}, {})",
                moving_piece.piece_type, from_x, from_y, to_x, to_y
            )
        };

        let promotion = if moving_piece.piece_type == Pawn && (to_x == 0 || to_x == BOARD_SIZE - 1)
        {
            Some(mov.promotion.unwrap_or(Queen))
        } else {
            None
        };
        if let Some(promotion_piece) = promotion {
            action_str.push_str(&format!(" and promotes to {promotion_piece:?}"));
        }

        if is_en_passant_capture {
            self.squares[from_x][to_y].piece = None;
        }
        self.squares[from_x][from_y].piece = None;
        let mut piece = moving_piece;
        piece.moves += 1;
        if let Some(promotion_piece) = promotion {
            piece.piece_type = promotion_piece;
        }
        self.squares[to_x][to_y].piece = Some(piece);

        if moving_piece.piece_type == Pawn || captured_piece.is_some() {
            self.half_moves = 0;
        } else {
            self.half_moves += 1;
        }

        let is_double_pawn_push =
            moving_piece.piece_type == Pawn && (from_x as isize - to_x as isize).abs() == 2;
        self.passant_square = if is_double_pawn_push {
            let middle_row = (from_x + to_x) / 2;
            Some(self.squares[middle_row][to_y])
        } else {
            None
        };

        self.revoke_castling_rights_for_square(mov.from);
        self.revoke_castling_rights_for_square(mov.to);

        if moving_piece.color == White {
            self.highlighted.clear();
        } else {
            self.full_moves += 1;
        }
        self.highlighted.insert(mov.from, moving_piece.color);
        self.highlighted.insert(mov.to, moving_piece.color);
        self.active_color = self.active_color.inverse();

        action_str
    }

    /// Moves the piece and increments the movements counter
    pub fn move_piece(&mut self, mov: Move) -> Result<String, ChessMoveError> {
        let (from_x, from_y) = mov.from;
        let (to_x, to_y) = mov.to;

        // Verify the move is within the bounds of the board
        if from_x >= BOARD_SIZE || from_y >= BOARD_SIZE || to_x >= BOARD_SIZE || to_y >= BOARD_SIZE
        {
            return Err(ChessMoveError::OutOfBounds);
        }

        // Ensure the start piece is not missing
        let piece = match self.squares[from_x][from_y].piece {
            Some(piece) => piece,
            None => return Err(ChessMoveError::StartPieceMissing),
        };

        // Whose turn is it?
        if piece.color != self.active_color {
            return Err(ChessMoveError::WrongPieceColor);
        }

        if let Some(promotion) = mov.promotion {
            if !matches!(promotion, Queen | Rook | Bishop | Knight) {
                return Err(ChessMoveError::InvalidPromotion);
            }
            if piece.piece_type != Pawn {
                return Err(ChessMoveError::InvalidPromotion);
            }
        }

        let candidate = match self.find_matching_legal_move(mov) {
            Some(candidate) => candidate,
            None => return Err(ChessMoveError::InvalidMove),
        };

        if candidate.castling {
            let castle_type = if candidate.to.1 == 6 {
                CastleKingside
            } else {
                CastleQueenside
            };
            return self.castle(piece.color, castle_type);
        }

        Ok(self.apply_move_unchecked(candidate))
    }

    /// Analyzes the board to tell if the king at the given position can castle
    ///
    /// ## Castling rules:
    ///
    /// 1. Neither the king nor the chosen rook has previously moved during the game.
    /// 2. There are no pieces between the king and the chosen rook.
    /// 3. The king is not currently in check.
    /// 4. The squares that the king passes over are not attacked by an enemy piece, nor is the square where the king lands.
    /// 5. The king does not pass through a square that is attacked by an enemy piece.
    ///
    /// ## Parameters
    ///
    /// * `color`: The player color. Either Black or White
    /// * `castle_type`: Either `ChessMove::CastleKingside` or `CastleQueenside`. If you pass something else the method
    ///   will fail silently and return false.
    /// * `check_empty_squares`: If false it will ignore rule number #2
    ///
    /// ## Return
    ///
    /// True if the King can castle
    pub fn can_castle(
        &self,
        color: Color,
        castle_type: ChessMove,
        check_empty_squares: bool,
    ) -> bool {
        let row = if color == Color::Black { 0 } else { 7 };
        let rook_col: usize;
        let empty_squares: Vec<(usize, usize)>;
        let king_path: Vec<(usize, usize)>;
        let has_right = match (color, castle_type) {
            (White, ChessMove::CastleKingside) => self.castling_rights.white_kingside,
            (White, ChessMove::CastleQueenside) => self.castling_rights.white_queenside,
            (Black, ChessMove::CastleKingside) => self.castling_rights.black_kingside,
            (Black, ChessMove::CastleQueenside) => self.castling_rights.black_queenside,
            _ => return false,
        };
        if !has_right {
            return false;
        }
        match castle_type {
            ChessMove::CastleKingside => {
                rook_col = DEFAULT_KINGSIDE_ROOK_COL;
                empty_squares = vec![(row, DEFAULT_KING_COL + 1), (row, DEFAULT_KING_COL + 2)];
                king_path = vec![(row, DEFAULT_KING_COL + 1), (row, DEFAULT_KING_COL + 2)];
            }
            CastleQueenside => {
                rook_col = DEFAULT_QUEENSIDE_ROOK_COL;
                empty_squares = vec![
                    (row, DEFAULT_KING_COL - 1),
                    (row, DEFAULT_KING_COL - 2),
                    (row, DEFAULT_KING_COL - 3),
                ];
                // Only the squares the king passes through/lands on matter for
                // attack checks (b1/b8 may be attacked without preventing castling).
                king_path = vec![(row, DEFAULT_KING_COL - 1), (row, DEFAULT_KING_COL - 2)];
            }
            _ => return false,
        }

        if let (Some(king), Some(rook)) = (
            self.squares[row][DEFAULT_KING_COL].piece,
            self.squares[row][rook_col].piece,
        ) {
            let targeted = self.targeted_squares(color.inverse());
            // Ensure that the pieces are the right type and color ...
            return king.piece_type == PieceType::King
                && rook.piece_type == Rook
                && rook.color == color
                && king.color == color
                // ... neither has moved
                && king.moves == 0
                && rook.moves == 0
                // ... the squares between them are empty
                && (!check_empty_squares
                    || empty_squares
                        .iter()
                        .all(|p| self.squares[p.0][p.1].is_empty()))
                // ... the king is not in check and does not pass through/land on check
                && !targeted.contains(&(row, DEFAULT_KING_COL))
                && !king_path.iter().any(|p| targeted.contains(p));
        }
        false
    }

    /// Performs castling, constrained by the rules described on `can_castle()`
    pub fn castle(
        &mut self,
        color: Color,
        castle_type: ChessMove,
    ) -> Result<String, ChessMoveError> {
        if color != self.active_color {
            return Err(ChessMoveError::WrongPieceColor);
        }

        let row = match color {
            White => 7,
            Black => 0,
        };

        let king_col = DEFAULT_KING_COL;
        let nw_king_col: usize;
        let rook_col: usize;
        let nw_rook_col: usize;

        match castle_type {
            ChessMove::CastleKingside => {
                nw_king_col = 6;
                rook_col = 7;
                nw_rook_col = 5;
            }
            CastleQueenside => {
                nw_king_col = 2;
                rook_col = 0;
                nw_rook_col = 3;
            }
            _ => {
                return Err(ChessMoveError::CastlingForbidden);
            }
        };

        if self.can_castle(color, castle_type, true) {
            let mut king = self.squares[row][king_col].piece.unwrap();
            king.moves += 1;
            let mut rook = self.squares[row][rook_col].piece.unwrap();
            rook.moves += 1;
            self.squares[row][king_col].piece = None;
            self.squares[row][nw_king_col].piece = Some(king);
            self.squares[row][rook_col].piece = None;
            self.squares[row][nw_rook_col].piece = Some(rook);

            self.revoke_castling_rights_for_square((row, king_col));
            self.half_moves += 1;
            self.passant_square = None;

            if color == White {
                // Clear highlighted squares
                self.highlighted.clear();
            } else {
                self.full_moves += 1;
            }

            // Highlight the involved squares
            self.highlighted.insert((row, king_col), color);
            self.highlighted.insert((row, nw_king_col), color);
            self.highlighted.insert((row, rook_col), color);
            self.highlighted.insert((row, nw_rook_col), color);

            // Toggle the active color
            self.active_color = self.active_color.inverse();

            let msg = format!(
                "castles {}",
                if castle_type == CastleKingside {
                    "kingside"
                } else {
                    "queenside"
                }
            );
            return Ok(msg);
        }

        Err(ChessMoveError::CastlingForbidden)
    }
}
