//! Game state with move history and undo.

use std::collections::HashMap;

use crate::core::error::MoveError;
use crate::core::mv::Move;
use crate::core::position::{DrawReason, GameResult, Position};

/// A mutable chess game container owning the position history.
///
/// # Examples
/// ```
/// use ajedrez::{Game, Move, MoveKind, Position, Square};
///
/// let mut game = Game::from_position(Position::initial());
/// let mv = Move::with_kind(
///     "e2".parse::<Square>().unwrap(),
///     "e4".parse::<Square>().unwrap(),
///     MoveKind::DoublePawnPush,
/// );
/// game.make_move(mv).unwrap();
/// assert_eq!(game.ply(), 1);
/// let undone = game.undo().unwrap();
/// assert_eq!(undone, mv);
/// assert_eq!(game.ply(), 0);
/// ```
#[derive(Debug, Clone)]
pub struct Game {
    positions: Vec<Position>,
    moves: Vec<Move>,
    repetition: HashMap<u64, usize>,
}

impl Game {
    /// Create a game from the standard initial position.
    pub fn new() -> Self {
        let pos = Position::initial();
        let mut repetition = HashMap::new();
        repetition.insert(pos.repetition_key(), 1);
        Self {
            positions: vec![pos],
            moves: Vec::new(),
            repetition,
        }
    }

    /// Create a game starting from `pos`.
    pub fn from_position(pos: Position) -> Self {
        let mut repetition = HashMap::new();
        repetition.insert(pos.repetition_key(), 1);
        Self {
            positions: vec![pos],
            moves: Vec::new(),
            repetition,
        }
    }

    /// Apply a move, recording it in the history.
    pub fn make_move(&mut self, mv: Move) -> Result<(), MoveError> {
        let new_pos = self.current().apply_move(mv)?;
        self.positions.push(new_pos);
        self.moves.push(mv);
        *self.repetition.entry(new_pos.repetition_key()).or_insert(0) += 1;
        Ok(())
    }

    /// Undo the last move, returning it if any.
    pub fn undo(&mut self) -> Option<Move> {
        if self.moves.is_empty() {
            return None;
        }
        let popped_pos = self.positions.pop().unwrap();
        let mv = self.moves.pop().unwrap();
        let key = popped_pos.repetition_key();
        if let Some(count) = self.repetition.get_mut(&key) {
            *count -= 1;
            if *count == 0 {
                self.repetition.remove(&key);
            }
        }
        Some(mv)
    }

    /// The current position.
    pub fn current(&self) -> &Position {
        self.positions.last().unwrap()
    }

    /// The moves played so far.
    pub fn moves(&self) -> &[Move] {
        &self.moves
    }

    /// All positions, including the initial one.
    pub fn positions(&self) -> &[Position] {
        &self.positions
    }

    /// Number of plies played.
    pub fn ply(&self) -> usize {
        self.moves.len()
    }

    /// Whether any position has occurred at least three times.
    ///
    /// # Examples
    /// ```
    /// use ajedrez::{Game, Move, MoveKind, Square};
    ///
    /// let mut game = Game::new();
    /// for _ in 0..2 {
    ///     game.make_move(Move::with_kind("g1".parse::<Square>().unwrap(), "f3".parse::<Square>().unwrap(), MoveKind::Normal)).unwrap();
    ///     game.make_move(Move::with_kind("g8".parse::<Square>().unwrap(), "f6".parse::<Square>().unwrap(), MoveKind::Normal)).unwrap();
    ///     game.make_move(Move::with_kind("f3".parse::<Square>().unwrap(), "g1".parse::<Square>().unwrap(), MoveKind::Normal)).unwrap();
    ///     game.make_move(Move::with_kind("f6".parse::<Square>().unwrap(), "g8".parse::<Square>().unwrap(), MoveKind::Normal)).unwrap();
    /// }
    /// assert!(game.is_repetition());
    /// ```
    pub fn is_repetition(&self) -> bool {
        self.repetition.values().any(|&count| count >= 3)
    }

    /// The game result, if the game is over.
    pub fn result(&self) -> Option<GameResult> {
        let cur = self.current();
        if cur.is_checkmate() {
            Some(GameResult::Win(cur.side_to_move().opposite()))
        } else if cur.is_stalemate() {
            Some(GameResult::Draw(DrawReason::Stalemate))
        } else if cur.is_draw_by_fifty() {
            Some(GameResult::Draw(DrawReason::FiftyMove))
        } else if cur.is_insufficient_material() {
            Some(GameResult::Draw(DrawReason::InsufficientMaterial))
        } else if self.is_repetition() {
            Some(GameResult::Draw(DrawReason::Repetition))
        } else {
            None
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}
