//! Position state.

use crate::core::attacks::is_square_attacked;
use crate::core::board::Board;
use crate::core::castling::{CastlingRights, CastlingSide};
use crate::core::color::Color;
use crate::core::error::{MoveError, PositionError};
use crate::core::mv::{Move, MoveKind};
use crate::core::piece::{PieceKind, PromotionPiece};
use crate::core::square::Square;

/// An immutable chess position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub(crate) board: Board,
    pub(crate) side_to_move: Color,
    pub(crate) castling: CastlingRights,
    pub(crate) en_passant: Option<Square>,
    pub(crate) halfmove_clock: u32,
    pub(crate) fullmove_number: u32,
}

impl Position {
    /// The standard starting position.
    pub fn initial() -> Self {
        Self {
            board: Board::starting(),
            side_to_move: Color::White,
            castling: CastlingRights::ALL,
            en_passant: None,
            halfmove_clock: 0,
            fullmove_number: 1,
        }
    }

    /// Construct a position, validating its invariants.
    ///
    /// # Examples
    /// ```
    /// use ajedrez::{Board, CastlingRights, Color, Position, PositionError};
    ///
    /// // A board with no white king is rejected.
    /// let board = Board::empty();
    /// let err = Position::new(
    ///     board,
    ///     Color::White,
    ///     CastlingRights::NONE,
    ///     None,
    ///     0,
    ///     1,
    /// )
    /// .unwrap_err();
    /// assert_eq!(err, PositionError::MissingWhiteKing);
    ///
    /// // A zero fullmove number is rejected.
    /// let board = Board::starting();
    /// let err = Position::new(
    ///     board,
    ///     Color::White,
    ///     CastlingRights::ALL,
    ///     None,
    ///     0,
    ///     0,
    /// )
    /// .unwrap_err();
    /// assert_eq!(err, PositionError::InvalidFullmoveNumber);
    /// ```
    pub fn new(
        board: Board,
        side_to_move: Color,
        castling: CastlingRights,
        en_passant: Option<Square>,
        halfmove_clock: u32,
        fullmove_number: u32,
    ) -> Result<Self, PositionError> {
        // Kings.
        let white_kings = board.count(Color::White, PieceKind::King);
        let black_kings = board.count(Color::Black, PieceKind::King);
        if white_kings == 0 {
            return Err(PositionError::MissingWhiteKing);
        }
        if black_kings == 0 {
            return Err(PositionError::MissingBlackKing);
        }
        if white_kings > 1 {
            return Err(PositionError::TooManyWhiteKings);
        }
        if black_kings > 1 {
            return Err(PositionError::TooManyBlackKings);
        }

        // No pawns on back ranks.
        for file in 0..8u8 {
            if let Some(piece) = board.get(Square::from_index(file).unwrap()) {
                if piece.kind == PieceKind::Pawn {
                    return Err(PositionError::PawnOnBackRank);
                }
            }
            if let Some(piece) = board.get(Square::from_index(56 + file).unwrap()) {
                if piece.kind == PieceKind::Pawn {
                    return Err(PositionError::PawnOnBackRank);
                }
            }
        }

        // En passant consistency.
        if let Some(ep) = en_passant {
            let ep_rank = ep.rank().index();
            let expected_rank = match side_to_move {
                Color::White => 5, // 6th rank
                Color::Black => 2, // 3rd rank
            };
            if ep_rank != expected_rank {
                return Err(PositionError::InconsistentEnPassant);
            }
            // The square itself must be empty.
            if board.get(ep).is_some() {
                return Err(PositionError::InconsistentEnPassant);
            }
            // The pawn that pushed must sit one rank behind.
            let pawn_rank = match side_to_move {
                Color::White => 4, // 5th rank
                Color::Black => 3, // 4th rank
            };
            let pawn_square = Square::from_index(pawn_rank * 8 + ep.file().index()).unwrap();
            match board.get(pawn_square) {
                Some(p) if p.color == side_to_move.opposite() && p.kind == PieceKind::Pawn => {}
                _ => return Err(PositionError::InconsistentEnPassant),
            }
        }

        // Castling rights require the king and the relevant rook.
        if castling.can(Color::White, CastlingSide::Kingside)
            && (board.get(Square::from_index(4).unwrap()).map(|p| p.kind) != Some(PieceKind::King)
                || board.get(Square::from_index(7).unwrap()).map(|p| p.kind)
                    != Some(PieceKind::Rook))
        {
            return Err(PositionError::InconsistentEnPassant);
        }
        if castling.can(Color::White, CastlingSide::Queenside)
            && (board.get(Square::from_index(4).unwrap()).map(|p| p.kind) != Some(PieceKind::King)
                || board.get(Square::from_index(0).unwrap()).map(|p| p.kind)
                    != Some(PieceKind::Rook))
        {
            return Err(PositionError::InconsistentEnPassant);
        }
        if castling.can(Color::Black, CastlingSide::Kingside)
            && (board.get(Square::from_index(60).unwrap()).map(|p| p.kind) != Some(PieceKind::King)
                || board.get(Square::from_index(63).unwrap()).map(|p| p.kind)
                    != Some(PieceKind::Rook))
        {
            return Err(PositionError::InconsistentEnPassant);
        }
        if castling.can(Color::Black, CastlingSide::Queenside)
            && (board.get(Square::from_index(60).unwrap()).map(|p| p.kind) != Some(PieceKind::King)
                || board.get(Square::from_index(56).unwrap()).map(|p| p.kind)
                    != Some(PieceKind::Rook))
        {
            return Err(PositionError::InconsistentEnPassant);
        }

        if fullmove_number == 0 {
            return Err(PositionError::InvalidFullmoveNumber);
        }

        // The side not to move must not be in check.
        let opponent = side_to_move.opposite();
        if let Some(king_sq) = board.find_king(opponent) {
            if is_square_attacked(&board, king_sq, side_to_move) {
                return Err(PositionError::SideToMoveInCheck);
            }
        }

        Ok(Self {
            board,
            side_to_move,
            castling,
            en_passant,
            halfmove_clock,
            fullmove_number,
        })
    }

    /// The board.
    pub fn board(&self) -> &Board {
        &self.board
    }

    /// Side to move.
    pub fn side_to_move(&self) -> Color {
        self.side_to_move
    }

    /// Castling rights.
    pub fn castling(&self) -> CastlingRights {
        self.castling
    }

    /// En passant target square, if any.
    pub fn en_passant(&self) -> Option<Square> {
        self.en_passant
    }

    /// Halfmove clock.
    pub fn halfmove_clock(&self) -> u32 {
        self.halfmove_clock
    }

    /// Fullmove number.
    pub fn fullmove_number(&self) -> u32 {
        self.fullmove_number
    }

    /// Whether the king of `color` is in check.
    pub fn is_in_check(&self, color: Color) -> bool {
        if let Some(king_sq) = self.board.find_king(color) {
            is_square_attacked(&self.board, king_sq, color.opposite())
        } else {
            false
        }
    }

    /// All legal moves for the side to move.
    pub fn legal_moves(&self) -> Vec<Move> {
        let mut out = Vec::new();
        let color = self.side_to_move();
        for from_idx in 0u8..64 {
            let from = Square::from_index(from_idx).unwrap();
            let piece = match self.board.get(from) {
                Some(p) if p.color == color => p,
                _ => continue,
            };
            // Generate candidate moves for this piece.
            let mut candidates: Vec<Move> = Vec::new();
            match piece.kind {
                PieceKind::Pawn => gen_pawn_moves(self, from, color, &mut candidates),
                PieceKind::Knight => gen_knight_moves(self, from, color, &mut candidates),
                PieceKind::King => gen_king_moves(self, from, color, &mut candidates),
                PieceKind::Bishop => gen_slider_moves(
                    self,
                    from,
                    color,
                    &[(1, 1), (1, -1), (-1, 1), (-1, -1)],
                    &mut candidates,
                ),
                PieceKind::Rook => gen_slider_moves(
                    self,
                    from,
                    color,
                    &[(1, 0), (-1, 0), (0, 1), (0, -1)],
                    &mut candidates,
                ),
                PieceKind::Queen => gen_slider_moves(
                    self,
                    from,
                    color,
                    &[
                        (1, 0),
                        (-1, 0),
                        (0, 1),
                        (0, -1),
                        (1, 1),
                        (1, -1),
                        (-1, 1),
                        (-1, -1),
                    ],
                    &mut candidates,
                ),
            }
            for mv in candidates {
                if self.apply_move(mv).is_ok() {
                    out.push(mv);
                }
            }
        }
        // Castling moves are generated in gen_king_moves only when king on starting square;
        // but ensure castling rights considered there.
        let _ = color;
        out
    }

    /// Legal moves originating from `square`.
    pub fn legal_moves_from(&self, square: Square) -> Vec<Move> {
        self.legal_moves()
            .into_iter()
            .filter(|m| m.from == square)
            .collect()
    }

    /// Whether the side to move is checkmated.
    pub fn is_checkmate(&self) -> bool {
        self.is_in_check(self.side_to_move()) && self.legal_moves().is_empty()
    }

    /// Whether the side to move is stalemated.
    pub fn is_stalemate(&self) -> bool {
        !self.is_in_check(self.side_to_move()) && self.legal_moves().is_empty()
    }

    /// Whether the position is a draw by the fifty-move rule.
    pub fn is_draw_by_fifty(&self) -> bool {
        self.halfmove_clock >= 100
    }

    /// Whether neither side can possibly checkmate the other (dead position).
    ///
    /// Covers the classic insufficient-material cases: king vs king,
    /// king + single minor vs king, and king + bishop vs king + bishop
    /// where the bishops sit on squares of the same color.
    pub fn is_insufficient_material(&self) -> bool {
        let board = self.board();
        let mut white_minors: Vec<(PieceKind, Square)> = Vec::new();
        let mut black_minors: Vec<(PieceKind, Square)> = Vec::new();
        let mut white_heavy = false;
        let mut black_heavy = false;

        for idx in 0u8..64 {
            let sq = Square::from_index(idx).unwrap();
            if let Some(piece) = board.get(sq) {
                if piece.kind == PieceKind::King {
                    continue;
                }
                match piece.kind {
                    PieceKind::Pawn | PieceKind::Rook | PieceKind::Queen => {
                        if piece.color == Color::White {
                            white_heavy = true;
                        } else {
                            black_heavy = true;
                        }
                    }
                    PieceKind::Bishop | PieceKind::Knight => {
                        if piece.color == Color::White {
                            white_minors.push((piece.kind, sq));
                        } else {
                            black_minors.push((piece.kind, sq));
                        }
                    }
                    PieceKind::King => {}
                }
            }
        }

        if white_heavy || black_heavy {
            return false;
        }

        // King vs king.
        if white_minors.is_empty() && black_minors.is_empty() {
            return true;
        }
        // King + single minor vs king.
        if white_minors.len() == 1 && black_minors.is_empty() {
            return true;
        }
        if black_minors.len() == 1 && white_minors.is_empty() {
            return true;
        }
        // King + bishop vs king + bishop, same-colored bishops.
        if white_minors.len() == 1 && black_minors.len() == 1 {
            if let (PieceKind::Bishop, w_sq) = white_minors[0] {
                if let (PieceKind::Bishop, b_sq) = black_minors[0] {
                    let w_color = (w_sq.file().index() + w_sq.rank().index()) % 2;
                    let b_color = (b_sq.file().index() + b_sq.rank().index()) % 2;
                    if w_color == b_color {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// A position key suitable for threefold-repetition detection.
    ///
    /// Includes the board, side to move, castling rights and en passant
    /// square, but deliberately excludes the halfmove clock and fullmove
    /// number, which do not affect repetition.
    pub fn repetition_key(&self) -> u64 {
        // FNV-1a over a canonical encoding of the position.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let prime: u64 = 0x0100_0000_01b3;

        for idx in 0u8..64 {
            let sq = Square::from_index(idx).unwrap();
            if let Some(piece) = self.board().get(sq) {
                let kind_code: u64 = match piece.kind {
                    PieceKind::Pawn => 1,
                    PieceKind::Knight => 2,
                    PieceKind::Bishop => 3,
                    PieceKind::Rook => 4,
                    PieceKind::Queen => 5,
                    PieceKind::King => 6,
                };
                let color_code: u64 = if piece.color == Color::White { 0 } else { 1 };
                // Encode square, kind and color into one mixed value.
                let value = (idx as u64 + 1) * 16 + kind_code * 2 + color_code;
                hash ^= value;
                hash = hash.wrapping_mul(prime);
            }
        }

        // Side to move.
        hash ^= if self.side_to_move() == Color::White {
            0xa1
        } else {
            0xb2
        };
        hash = hash.wrapping_mul(prime);

        // Castling rights.
        let cr = self.castling();
        let mut cr_code: u64 = 0;
        if cr.can(Color::White, CastlingSide::Kingside) {
            cr_code |= 1;
        }
        if cr.can(Color::White, CastlingSide::Queenside) {
            cr_code |= 2;
        }
        if cr.can(Color::Black, CastlingSide::Kingside) {
            cr_code |= 4;
        }
        if cr.can(Color::Black, CastlingSide::Queenside) {
            cr_code |= 8;
        }
        hash ^= cr_code;
        hash = hash.wrapping_mul(prime);

        // En passant square.
        if let Some(ep) = self.en_passant() {
            hash ^= (ep.index() as u64 + 1) * 31;
            hash = hash.wrapping_mul(prime);
        }

        hash
    }

    /// Classify the game result, if the game is over.
    pub fn game_result(&self) -> Option<GameResult> {
        if self.is_checkmate() {
            Some(GameResult::Win(self.side_to_move().opposite()))
        } else if self.is_stalemate() {
            Some(GameResult::Draw(DrawReason::Stalemate))
        } else if self.is_draw_by_fifty() {
            Some(GameResult::Draw(DrawReason::FiftyMove))
        } else if self.is_insufficient_material() {
            Some(GameResult::Draw(DrawReason::InsufficientMaterial))
        } else {
            None
        }
    }

    /// Standard algebraic notation for `mv` in this position.
    pub fn san(&self, mv: Move) -> String {
        // Castling.
        if matches!(
            mv.kind,
            MoveKind::CastleKingside | MoveKind::CastleQueenside
        ) {
            let base = if matches!(mv.kind, MoveKind::CastleKingside) {
                "O-O"
            } else {
                "O-O-O"
            };
            let new_pos = self.apply_move(mv).unwrap();
            let suffix = check_suffix(&new_pos);
            return format!("{}{}", base, suffix);
        }

        let piece = self.board().get(mv.from).unwrap();
        let is_capture = self.board().get(mv.to).is_some() || mv.kind == MoveKind::EnPassant;

        let promo_suffix = if let MoveKind::Promotion(p) = mv.kind {
            format!(
                "={}",
                match p {
                    PromotionPiece::Queen => "Q",
                    PromotionPiece::Rook => "R",
                    PromotionPiece::Bishop => "B",
                    PromotionPiece::Knight => "N",
                }
            )
        } else {
            String::new()
        };

        let new_pos = self.apply_move(mv).unwrap();
        let suffix = check_suffix(&new_pos);

        if piece.kind == PieceKind::Pawn {
            let mut s = String::new();
            if is_capture {
                use std::fmt::Write as _;
                let _ = write!(s, "{}x{}", (b'a' + mv.from.file().index()) as char, mv.to);
            } else {
                use std::fmt::Write as _;
                let _ = write!(s, "{}", mv.to);
            }
            s.push_str(&promo_suffix);
            s.push_str(&suffix);
            return s;
        }

        let letter = match piece.kind {
            PieceKind::King => 'K',
            PieceKind::Queen => 'Q',
            PieceKind::Rook => 'R',
            PieceKind::Bishop => 'B',
            PieceKind::Knight => 'N',
            PieceKind::Pawn => ' ',
        };

        // Disambiguation.
        let candidates: Vec<Move> = self
            .legal_moves()
            .into_iter()
            .filter(|m| m.to == mv.to && m.from != mv.from)
            .filter(|m| self.board().get(m.from).map(|p| p.kind) == Some(piece.kind))
            .collect();

        let need_file = candidates.iter().any(|m| m.from.file() == mv.from.file());
        let need_rank = candidates.iter().any(|m| m.from.rank() == mv.from.rank());

        let disambig = if candidates.is_empty() {
            String::new()
        } else if need_file && need_rank {
            format!("{}", mv.from)
        } else if need_file {
            format!("{}", mv.from.rank().number())
        } else {
            format!("{}", mv.from.file().to_char())
        };

        let mut s = String::new();
        use std::fmt::Write as _;
        let _ = write!(s, "{}{}", letter, disambig);
        if is_capture {
            s.push('x');
        }
        let _ = write!(s, "{}", mv.to);
        s.push_str(&promo_suffix);
        s.push_str(&suffix);
        s
    }

    /// Parse a UCI move string in this position.
    pub fn parse_uci(&self, s: &str) -> Result<Move, MoveError> {
        let s = s.trim();
        if s.len() < 4 {
            return Err(MoveError::IllegalMovement);
        }
        let from: Square = s[0..2].parse().map_err(|_| MoveError::IllegalMovement)?;
        let to: Square = s[2..4].parse().map_err(|_| MoveError::IllegalMovement)?;
        let promo = if s.len() >= 5 {
            match s.chars().nth(4) {
                Some('q') | Some('Q') => Some(PromotionPiece::Queen),
                Some('r') | Some('R') => Some(PromotionPiece::Rook),
                Some('b') | Some('B') => Some(PromotionPiece::Bishop),
                Some('n') | Some('N') => Some(PromotionPiece::Knight),
                _ => return Err(MoveError::IllegalMovement),
            }
        } else {
            None
        };

        for cand in self.legal_moves() {
            if cand.from != from || cand.to != to {
                continue;
            }
            match (cand.kind, promo) {
                (MoveKind::Promotion(p), Some(pr)) if p == pr => return Ok(cand),
                (MoveKind::Promotion(_), None) => continue,
                (MoveKind::Promotion(_), Some(_)) => continue,
                (_, None) => return Ok(cand),
                (_, Some(_)) => continue,
            }
        }
        Err(MoveError::IllegalMovement)
    }

    /// Parse a SAN move string in this position.
    pub fn parse_san(&self, s: &str) -> Result<Move, MoveError> {
        let needle = normalize_san(s);
        let mut found: Option<Move> = None;
        let mut count = 0usize;
        for cand in self.legal_moves() {
            let cand_san = normalize_san(&self.san(cand));
            if cand_san == needle {
                found = Some(cand);
                count += 1;
            }
        }
        if count == 1 {
            found.ok_or(MoveError::IllegalMovement)
        } else {
            Err(MoveError::IllegalMovement)
        }
    }
}

fn check_suffix(pos: &Position) -> String {
    if pos.is_checkmate() {
        "#".to_string()
    } else if pos.is_in_check(pos.side_to_move()) {
        "+".to_string()
    } else {
        String::new()
    }
}

fn normalize_san(s: &str) -> String {
    s.trim()
        .trim_end_matches('+')
        .trim_end_matches('#')
        .trim()
        .to_string()
}

/// Why a game ended in a draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawReason {
    /// The side to move has no legal moves and is not in check.
    Stalemate,
    /// The fifty-move rule.
    FiftyMove,
    /// Neither side can possibly checkmate the other.
    InsufficientMaterial,
    /// The same position occurred three times.
    Repetition,
}

/// Outcome of a finished game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameResult {
    /// A side won.
    Win(Color),
    /// The game is a draw, with a reason.
    Draw(DrawReason),
}

// --- pseudo-legal move generation helpers ---

fn gen_pawn_moves(pos: &Position, from: Square, color: Color, out: &mut Vec<Move>) {
    let board = pos.board();
    let dir: i32 = match color {
        Color::White => 1,
        Color::Black => -1,
    };
    let fr = from.rank().index() as i32;
    let ff = from.file().index() as i32;
    let last_rank = match color {
        Color::White => 7i32,
        Color::Black => 0i32,
    };
    let start_rank = match color {
        Color::White => 1i32,
        Color::Black => 6i32,
    };

    // Forward one.
    let tr = fr + dir;
    if (0..8).contains(&tr) {
        let to = Square::from_index((tr as u8) * 8 + ff as u8).unwrap();
        if board.get(to).is_none() {
            if tr == last_rank {
                for promo in [
                    PromotionPiece::Queen,
                    PromotionPiece::Rook,
                    PromotionPiece::Bishop,
                    PromotionPiece::Knight,
                ] {
                    out.push(Move::with_kind(from, to, MoveKind::Promotion(promo)));
                }
            } else {
                out.push(Move::with_kind(from, to, MoveKind::Normal));
            }
            // Forward two.
            if fr == start_rank {
                let tr2 = fr + 2 * dir;
                let mid = Square::from_index(((fr + dir) as u8) * 8 + ff as u8).unwrap();
                let to2 = Square::from_index((tr2 as u8) * 8 + ff as u8).unwrap();
                if board.get(mid).is_none() && board.get(to2).is_none() {
                    out.push(Move::with_kind(from, to2, MoveKind::DoublePawnPush));
                }
            }
        }
    }

    // Captures.
    for df in [-1i32, 1i32] {
        let tf = ff + df;
        let tr = fr + dir;
        if !(0..8).contains(&tf) || !(0..8).contains(&tr) {
            continue;
        }
        let to = Square::from_index((tr as u8) * 8 + tf as u8).unwrap();
        // normal capture
        if let Some(p) = board.get(to) {
            if p.color != color {
                if tr == last_rank {
                    for promo in [
                        PromotionPiece::Queen,
                        PromotionPiece::Rook,
                        PromotionPiece::Bishop,
                        PromotionPiece::Knight,
                    ] {
                        out.push(Move::with_kind(from, to, MoveKind::Promotion(promo)));
                    }
                } else {
                    out.push(Move::with_kind(from, to, MoveKind::Capture));
                }
            }
        }
        // en passant
        if pos.en_passant() == Some(to) {
            out.push(Move::with_kind(from, to, MoveKind::EnPassant));
        }
    }
}

fn gen_knight_moves(pos: &Position, from: Square, color: Color, out: &mut Vec<Move>) {
    let board = pos.board();
    let (fr, ff) = (from.rank().index() as i32, from.file().index() as i32);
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
        let tr = fr + dr;
        let tf = ff + df;
        if !(0..8).contains(&tr) || !(0..8).contains(&tf) {
            continue;
        }
        let to = Square::from_index((tr as u8) * 8 + (tf as u8)).unwrap();
        match board.get(to) {
            None => out.push(Move::with_kind(from, to, MoveKind::Normal)),
            Some(p) if p.color != color => out.push(Move::with_kind(from, to, MoveKind::Capture)),
            _ => {}
        }
    }
}

fn gen_king_moves(pos: &Position, from: Square, color: Color, out: &mut Vec<Move>) {
    let board = pos.board();
    let (fr, ff) = (from.rank().index() as i32, from.file().index() as i32);
    for dr in -1i32..=1 {
        for df in -1i32..=1 {
            if dr == 0 && df == 0 {
                continue;
            }
            let tr = fr + dr;
            let tf = ff + df;
            if !(0..8).contains(&tr) || !(0..8).contains(&tf) {
                continue;
            }
            let to = Square::from_index((tr as u8) * 8 + (tf as u8)).unwrap();
            match board.get(to) {
                None => out.push(Move::with_kind(from, to, MoveKind::Normal)),
                Some(p) if p.color != color => {
                    out.push(Move::with_kind(from, to, MoveKind::Capture))
                }
                _ => {}
            }
        }
    }
    // Castling candidates.
    let starting_square = match color {
        Color::White => Square::from_index(4).unwrap(),
        Color::Black => Square::from_index(60).unwrap(),
    };
    if from == starting_square {
        if pos
            .castling()
            .can(color, crate::core::castling::CastlingSide::Kingside)
        {
            let to = match color {
                Color::White => Square::from_index(6).unwrap(),
                Color::Black => Square::from_index(62).unwrap(),
            };
            out.push(Move::with_kind(from, to, MoveKind::CastleKingside));
        }
        if pos
            .castling()
            .can(color, crate::core::castling::CastlingSide::Queenside)
        {
            let to = match color {
                Color::White => Square::from_index(2).unwrap(),
                Color::Black => Square::from_index(58).unwrap(),
            };
            out.push(Move::with_kind(from, to, MoveKind::CastleQueenside));
        }
    }
}

fn gen_slider_moves(
    pos: &Position,
    from: Square,
    color: Color,
    dirs: &[(i32, i32)],
    out: &mut Vec<Move>,
) {
    let board = pos.board();
    let (r, f) = (from.rank().index() as i32, from.file().index() as i32);
    for &(dr, df) in dirs {
        let mut cr = r + dr;
        let mut cf = f + df;
        while (0..8).contains(&cr) && (0..8).contains(&cf) {
            let to = Square::from_index((cr as u8) * 8 + (cf as u8)).unwrap();
            match board.get(to) {
                None => out.push(Move::with_kind(from, to, MoveKind::Normal)),
                Some(p) if p.color != color => {
                    out.push(Move::with_kind(from, to, MoveKind::Capture));
                    break;
                }
                Some(_) => break,
            }
            cr += dr;
            cf += df;
        }
    }
}
