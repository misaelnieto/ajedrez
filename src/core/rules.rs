//! Applying moves to a position.

use super::board::Board;
use super::castling::{CastlingRights, CastlingSide};
use super::color::Color;
use super::error::MoveError;
use super::mv::{Move, MoveKind};
use super::piece::{Piece, PieceKind};
use super::position::Position;
use super::square::Square;

impl Position {
    /// Apply a move, returning the resulting position.
    pub fn apply_move(&self, mv: Move) -> Result<Position, MoveError> {
        let piece = self
            .board()
            .get(mv.from)
            .ok_or(MoveError::NoPieceOnOrigin)?;
        if piece.color != self.side_to_move() {
            return Err(MoveError::OpponentPieceOnOrigin);
        }
        if mv.from == mv.to {
            return Err(MoveError::IllegalMovement);
        }

        let dest = self.board().get(mv.to);

        // Kind consistency with the board.
        match mv.kind {
            MoveKind::Normal => {
                if dest.is_some() {
                    return Err(MoveError::InvalidMoveKind);
                }
            }
            MoveKind::Capture => match dest {
                Some(p) if p.color != piece.color => {}
                _ => return Err(MoveError::InvalidMoveKind),
            },
            MoveKind::DoublePawnPush => {
                if dest.is_some() {
                    return Err(MoveError::InvalidMoveKind);
                }
            }
            MoveKind::EnPassant => {
                if dest.is_some() {
                    return Err(MoveError::InvalidMoveKind);
                }
                if self.en_passant() != Some(mv.to) {
                    return Err(MoveError::InvalidMoveKind);
                }
            }
            MoveKind::Promotion(_) => {
                if dest.is_some_and(|p| p.color == piece.color) {
                    return Err(MoveError::InvalidMoveKind);
                }
            }
            MoveKind::CastleKingside | MoveKind::CastleQueenside => {}
        }

        // Promotion piece validity.
        if let MoveKind::Promotion(promo) = mv.kind {
            let _ = promo;
        }

        // Geometry validation.
        match mv.kind {
            MoveKind::CastleKingside => {
                validate_castle(self, piece.color, CastlingSide::Kingside)?;
            }
            MoveKind::CastleQueenside => {
                validate_castle(self, piece.color, CastlingSide::Queenside)?;
            }
            _ => {
                validate_geometry(self, mv, piece)?;
            }
        }

        // Promotion requires a pawn reaching the last rank.
        if let MoveKind::Promotion(promo) = mv.kind {
            if piece.kind != PieceKind::Pawn {
                return Err(MoveError::InvalidMoveKind);
            }
            let last_rank = match piece.color {
                Color::White => 7u8,
                Color::Black => 0u8,
            };
            if mv.to.rank().index() != last_rank {
                return Err(MoveError::InvalidMoveKind);
            }
            let _ = promo;
        } else if piece.kind == PieceKind::Pawn {
            let last_rank = match piece.color {
                Color::White => 7u8,
                Color::Black => 0u8,
            };
            if mv.to.rank().index() == last_rank {
                return Err(MoveError::MissingPromotion);
            }
        }

        // Build the new board.
        let mut new_board = *self.board();
        let mut captured: Option<Piece> = None;

        match mv.kind {
            MoveKind::EnPassant => {
                // Remove the captured pawn behind the destination.
                let captured_square =
                    Square::from_index(mv.from.rank().index() * 8 + mv.to.file().index()).unwrap();
                captured = new_board.get(captured_square);
                new_board.clear(captured_square);
                new_board.clear(mv.from);
                let mut p = piece;
                if let MoveKind::Promotion(promo) = mv.kind {
                    p.kind = promo.kind();
                }
                new_board.set(mv.to, p);
            }
            MoveKind::CastleKingside => {
                let row = match piece.color {
                    Color::White => 0u8,
                    Color::Black => 7u8,
                };
                let king_from = Square::from_index(row * 8 + 4).unwrap();
                let king_to = Square::from_index(row * 8 + 6).unwrap();
                let rook_from = Square::from_index(row * 8 + 7).unwrap();
                let rook_to = Square::from_index(row * 8 + 5).unwrap();
                new_board.clear(king_from);
                new_board.clear(rook_from);
                new_board.set(king_to, piece);
                if let Some(rook) = self.board().get(rook_from) {
                    new_board.set(rook_to, rook);
                }
                let _ = (king_from, king_to);
            }
            MoveKind::CastleQueenside => {
                let row = match piece.color {
                    Color::White => 0u8,
                    Color::Black => 7u8,
                };
                let king_from = Square::from_index(row * 8 + 4).unwrap();
                let king_to = Square::from_index(row * 8 + 2).unwrap();
                let rook_from = Square::from_index(row * 8).unwrap();
                let rook_to = Square::from_index(row * 8 + 3).unwrap();
                new_board.clear(king_from);
                new_board.clear(rook_from);
                new_board.set(king_to, piece);
                if let Some(rook) = self.board().get(rook_from) {
                    new_board.set(rook_to, rook);
                }
                let _ = (king_from, king_to);
            }
            _ => {
                captured = new_board.move_piece(mv.from, mv.to);
                // Apply promotion.
                if let MoveKind::Promotion(promo) = mv.kind {
                    if let Some(p) = new_board.get(mv.to) {
                        let mut p = p;
                        p.kind = promo.kind();
                        new_board.set(mv.to, p);
                    }
                }
            }
        }

        // Update castling rights.
        let mut castling = self.castling();
        // King moved.
        if piece.kind == PieceKind::King {
            castling.revoke_color(piece.color);
        }
        // Rook moved from its corner.
        revoke_rook_move(&mut castling, mv.from, piece.color);
        // Rook captured on a corner.
        if let Some(cap) = captured {
            if cap.kind == PieceKind::Rook {
                revoke_rook_capture(&mut castling, mv.to, cap.color);
            }
        }
        // Castling itself revokes.
        match mv.kind {
            MoveKind::CastleKingside | MoveKind::CastleQueenside => {
                castling.revoke_color(piece.color);
            }
            _ => {}
        }

        // En passant square.
        let is_double_push = matches!(mv.kind, MoveKind::DoublePawnPush);
        let en_passant = if is_double_push {
            let middle_rank = (mv.from.rank().index() + mv.to.rank().index()) / 2;
            Some(Square::from_index(middle_rank * 8 + mv.to.file().index()).unwrap())
        } else {
            None
        };

        // Halfmove clock.
        let halfmove_clock = if piece.kind == PieceKind::Pawn
            || captured.is_some()
            || matches!(mv.kind, MoveKind::EnPassant)
        {
            0
        } else {
            self.halfmove_clock() + 1
        };

        // Fullmove number.
        let fullmove_number = if self.side_to_move() == Color::Black {
            self.fullmove_number() + 1
        } else {
            self.fullmove_number()
        };

        let new_position = Position {
            board: new_board,
            side_to_move: self.side_to_move().opposite(),
            castling,
            en_passant,
            halfmove_clock,
            fullmove_number,
        };

        // Legality: own king not in check.
        let mover = piece.color;
        if new_position.is_in_check(mover) {
            return Err(MoveError::LeavesKingInCheck);
        }

        Ok(new_position)
    }
}

fn revoke_rook_move(castling: &mut CastlingRights, from: Square, color: Color) {
    let (row, col) = (from.rank().index(), from.file().index());
    if color == Color::White && row == 0 {
        match col {
            0 => castling.revoke_queenside(Color::White),
            7 => castling.revoke_kingside(Color::White),
            _ => {}
        }
    } else if color == Color::Black && row == 7 {
        match col {
            0 => castling.revoke_queenside(Color::Black),
            7 => castling.revoke_kingside(Color::Black),
            _ => {}
        }
    }
}

fn revoke_rook_capture(castling: &mut CastlingRights, to: Square, color: Color) {
    let (row, col) = (to.rank().index(), to.file().index());
    if color == Color::White && row == 0 {
        match col {
            0 => castling.revoke_queenside(Color::White),
            7 => castling.revoke_kingside(Color::White),
            _ => {}
        }
    } else if color == Color::Black && row == 7 {
        match col {
            0 => castling.revoke_queenside(Color::Black),
            7 => castling.revoke_kingside(Color::Black),
            _ => {}
        }
    }
}

fn validate_castle(pos: &Position, color: Color, side: CastlingSide) -> Result<(), MoveError> {
    use crate::core::attacks::is_square_attacked;
    if !pos.castling().can(color, side) {
        return Err(MoveError::CastlingNotAllowed);
    }
    let row = match color {
        Color::White => 0u8,
        Color::Black => 7u8,
    };
    let (king_col, rook_col, path) = match side {
        CastlingSide::Kingside => (4u8, 7u8, vec![5u8, 6u8]),
        CastlingSide::Queenside => (4u8, 0u8, vec![3u8, 2u8]),
    };
    // King and rook present.
    let king_sq = Square::from_index(row * 8 + king_col).unwrap();
    let rook_sq = Square::from_index(row * 8 + rook_col).unwrap();
    let king = pos
        .board()
        .get(king_sq)
        .ok_or(MoveError::CastlingNotAllowed)?;
    let rook = pos
        .board()
        .get(rook_sq)
        .ok_or(MoveError::CastlingNotAllowed)?;
    if king.kind != PieceKind::King || king.color != color {
        return Err(MoveError::CastlingNotAllowed);
    }
    if rook.kind != PieceKind::Rook || rook.color != color {
        return Err(MoveError::CastlingNotAllowed);
    }
    // Empty squares between.
    let empty_cols: Vec<u8> = match side {
        CastlingSide::Kingside => vec![5, 6],
        CastlingSide::Queenside => vec![1, 2, 3],
    };
    for &c in &empty_cols {
        if pos
            .board()
            .get(Square::from_index(row * 8 + c).unwrap())
            .is_some()
        {
            return Err(MoveError::CastlingNotAllowed);
        }
    }
    // King not in check, and path squares not attacked.
    let opponent = color.opposite();
    if is_square_attacked(pos.board(), king_sq, opponent) {
        return Err(MoveError::CastlingNotAllowed);
    }
    for &c in &path {
        let sq = Square::from_index(row * 8 + c).unwrap();
        if is_square_attacked(pos.board(), sq, opponent) {
            return Err(MoveError::CastlingNotAllowed);
        }
    }
    let _ = (path, rook_sq);
    Ok(())
}

fn validate_geometry(pos: &Position, mv: Move, piece: Piece) -> Result<(), MoveError> {
    let from = mv.from;
    let to = mv.to;
    let (fr, ff) = (from.rank().index() as i32, from.file().index() as i32);
    let (tr, tf) = (to.rank().index() as i32, to.file().index() as i32);
    let dr = tr - fr;
    let df = tf - ff;

    match piece.kind {
        PieceKind::Pawn => {
            let dir: i32 = match piece.color {
                Color::White => 1,
                Color::Black => -1,
            };
            // Forward one.
            if df == 0 && dr == dir {
                if pos.board().get(to).is_some() {
                    return Err(MoveError::IllegalMovement);
                }
                // Kind must be Normal or Capture? capture requires diagonal.
                if matches!(mv.kind, MoveKind::Capture) {
                    return Err(MoveError::InvalidMoveKind);
                }
                return Ok(());
            }
            // Forward two from starting rank.
            if df == 0 && dr == 2 * dir {
                let start_rank = match piece.color {
                    Color::White => 1i32,
                    Color::Black => 6i32,
                };
                if fr != start_rank {
                    return Err(MoveError::IllegalMovement);
                }
                let mid = Square::from_index(((fr + dir) as u8) * 8 + ff as u8).unwrap();
                if pos.board().get(mid).is_some() || pos.board().get(to).is_some() {
                    return Err(MoveError::IllegalMovement);
                }
                if !matches!(mv.kind, MoveKind::DoublePawnPush) {
                    return Err(MoveError::InvalidMoveKind);
                }
                return Ok(());
            }
            // Diagonal capture.
            if dr == dir && (df == -1 || df == 1) {
                match mv.kind {
                    MoveKind::Capture | MoveKind::EnPassant | MoveKind::Promotion(_) => {}
                    _ => return Err(MoveError::InvalidMoveKind),
                }
                if matches!(mv.kind, MoveKind::EnPassant) {
                    // destination empty, ep square matches (checked above)
                    if pos.board().get(to).is_some() {
                        return Err(MoveError::IllegalMovement);
                    }
                } else if let Some(p) = pos.board().get(to) {
                    if p.color == piece.color {
                        return Err(MoveError::IllegalMovement);
                    }
                } else {
                    return Err(MoveError::IllegalMovement);
                }
                return Ok(());
            }
            Err(MoveError::IllegalMovement)
        }
        PieceKind::Knight => {
            if !((dr.abs() == 2 && df.abs() == 1) || (dr.abs() == 1 && df.abs() == 2)) {
                return Err(MoveError::IllegalMovement);
            }
            // destination not own piece (checked by caller consistency, but recheck)
            if let Some(p) = pos.board().get(to) {
                if p.color == piece.color {
                    return Err(MoveError::OwnPieceOnDestination);
                }
            }
            Ok(())
        }
        PieceKind::King => {
            if dr.abs() <= 1 && df.abs() <= 1 && !(dr == 0 && df == 0) {
                if let Some(p) = pos.board().get(to) {
                    if p.color == piece.color {
                        return Err(MoveError::OwnPieceOnDestination);
                    }
                }
                Ok(())
            } else {
                Err(MoveError::IllegalMovement)
            }
        }
        PieceKind::Bishop => {
            if dr.abs() != df.abs() || dr == 0 {
                return Err(MoveError::IllegalMovement);
            }
            if !path_clear(pos.board(), from, to) {
                return Err(MoveError::IllegalMovement);
            }
            if let Some(p) = pos.board().get(to) {
                if p.color == piece.color {
                    return Err(MoveError::OwnPieceOnDestination);
                }
            }
            Ok(())
        }
        PieceKind::Rook => {
            if !(dr == 0 || df == 0) || (dr == 0 && df == 0) {
                return Err(MoveError::IllegalMovement);
            }
            if !path_clear(pos.board(), from, to) {
                return Err(MoveError::IllegalMovement);
            }
            if let Some(p) = pos.board().get(to) {
                if p.color == piece.color {
                    return Err(MoveError::OwnPieceOnDestination);
                }
            }
            Ok(())
        }
        PieceKind::Queen => {
            if dr == 0 && df == 0 {
                return Err(MoveError::IllegalMovement);
            }
            let straight = dr == 0 || df == 0;
            let diagonal = dr.abs() == df.abs();
            if !straight && !diagonal {
                return Err(MoveError::IllegalMovement);
            }
            if !path_clear(pos.board(), from, to) {
                return Err(MoveError::IllegalMovement);
            }
            if let Some(p) = pos.board().get(to) {
                if p.color == piece.color {
                    return Err(MoveError::OwnPieceOnDestination);
                }
            }
            Ok(())
        }
    }
}

fn path_clear(board: &Board, from: Square, to: Square) -> bool {
    let (mut r, mut f) = (from.rank().index() as i32, from.file().index() as i32);
    let (tr, tf) = (to.rank().index() as i32, to.file().index() as i32);
    let dr = (tr - r).signum();
    let df = (tf - f).signum();
    loop {
        r += dr;
        f += df;
        if r == tr && f == tf {
            break;
        }
        let idx = (r * 8 + f) as u8;
        if board.get(Square::from_index(idx).unwrap()).is_some() {
            return false;
        }
    }
    true
}
