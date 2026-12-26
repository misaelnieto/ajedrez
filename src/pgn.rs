#![allow(missing_docs)]
//! PGN parsing for [`Position`].
//!
//! This module is gated behind the `pgn` feature (enabled by default) and
//! depends on the `fen` feature for the underlying position state.

use std::collections::HashMap;
use std::fmt::Write;

use pest::iterators::Pair;
use pest::Parser;
use pest_derive::Parser;

use crate::{Color, Move, MoveError, MoveKind, PieceKind, Position, PromotionPiece, Square};

#[derive(Parser)]
#[grammar = "pgn.pest"]
struct PGNParser;

#[derive(Debug, Clone, Copy)]
struct PieceMove {
    piece: PieceKind,
    color: Color,
    to_row: u8,
    to_col: u8,
    row_disambiguator: Option<u8>,
    col_disambiguator: Option<u8>,
    promotion: Option<PromotionPiece>,
}

impl PieceMove {
    fn from_rule(parsed_move: Pair<Rule>) -> Self {
        let mut mp = PieceMove {
            piece: PieceKind::Pawn,
            color: Color::White,
            to_row: 0,
            to_col: 0,
            row_disambiguator: None,
            col_disambiguator: None,
            promotion: None,
        };

        for part in parsed_move.into_inner() {
            match part.as_rule() {
                Rule::piece => {
                    mp.piece = match part.as_str() {
                        "K" => PieceKind::King,
                        "Q" => PieceKind::Queen,
                        "R" => PieceKind::Rook,
                        "B" => PieceKind::Bishop,
                        "N" => PieceKind::Knight,
                        _ => PieceKind::Pawn,
                    }
                }
                Rule::disambiguator | Rule::from_file | Rule::files => {
                    let text = part.as_str();
                    if let Some(c) = text.chars().next() {
                        if c.is_ascii_lowercase() {
                            mp.col_disambiguator = Some(c as u8 - b'a');
                        } else if let Ok(n) = text.parse::<u8>() {
                            if (1..=8).contains(&n) {
                                mp.row_disambiguator = Some(n - 1);
                            }
                        }
                    }
                }
                Rule::to_file => {
                    let c = part.as_str().chars().next().unwrap();
                    mp.to_col = c as u8 - b'a';
                }
                Rule::to_rank | Rule::promoted_ranks => {
                    let n: u8 = part.as_str().parse().unwrap();
                    mp.to_row = n - 1;
                }
                Rule::promoted_piece => {
                    mp.promotion = match part.as_str() {
                        "Q" => Some(PromotionPiece::Queen),
                        "R" => Some(PromotionPiece::Rook),
                        "B" => Some(PromotionPiece::Bishop),
                        "N" => Some(PromotionPiece::Knight),
                        _ => None,
                    };
                }
                _ => {}
            }
        }
        mp
    }

    fn target_square(&self) -> Square {
        Square::from_index(self.to_row * 8 + self.to_col).unwrap()
    }
}

pub struct PGNGame<'a> {
    board: Position,
    metadata: HashMap<String, String>,
    game_result: String,
    moves: Vec<Pair<'a, Rule>>,
}

impl<'a> PGNGame<'a> {
    pub fn new(pgn_str: &'a str) -> Option<PGNGame<'a>> {
        let parsed_pgn = PGNParser::parse(Rule::game, pgn_str).ok()?.next()?;
        let mut g = PGNGame {
            board: Position::initial(),
            metadata: HashMap::new(),
            game_result: String::new(),
            moves: Vec::new(),
        };

        for child_node in parsed_pgn.into_inner() {
            match child_node.as_rule() {
                Rule::metadata_block => {
                    let mut inner_pairs = child_node.into_inner();
                    let key = inner_pairs.next()?.as_str().to_string();
                    let value = inner_pairs.next()?.as_str().to_string();
                    g.metadata.insert(key, value);
                }
                Rule::game_result => {
                    g.game_result = child_node.as_str().to_string();
                }
                Rule::move_list => {
                    g.moves.extend(child_node.into_inner());
                }
                _ => {}
            }
        }

        Some(g)
    }

    pub fn play(mut self) {
        let _ = self.play_silently();
    }

    pub fn play_silently(&mut self) -> Result<(), MoveError> {
        for ix in 0..self.moves.len() {
            let full_move = self.moves[ix].clone();
            self.process_move_pair(&full_move)?;
        }
        Ok(())
    }

    pub fn metadata(&self) -> &HashMap<String, String> {
        &self.metadata
    }

    pub fn game_result(&self) -> &str {
        &self.game_result
    }

    pub fn moves_count(&self) -> usize {
        self.moves.len()
    }

    pub fn board(&self) -> &Position {
        &self.board
    }

    pub fn as_fen(&self) -> String {
        self.board.to_fen()
    }

    pub fn process_move_pair(&mut self, move_pair: &Pair<Rule>) -> Result<String, MoveError> {
        let mut move_number: usize = 0;
        let mut log_str = String::new();
        for mv in move_pair.clone().into_inner() {
            match mv.as_rule() {
                Rule::move_number => {
                    move_number = mv.as_str().parse().unwrap_or(0);
                    write!(log_str, "Move {move_number}: ").unwrap();
                }
                Rule::white_move => {
                    write!(
                        log_str,
                        "White: {}",
                        self.process_complete_move(move_number, Color::White, &mv)?
                    )
                    .unwrap();
                }
                Rule::black_move => {
                    write!(
                        log_str,
                        " | Black: {}",
                        self.process_complete_move(move_number, Color::Black, &mv)?
                    )
                    .unwrap();
                }
                _ => {}
            }
        }
        Ok(log_str)
    }

    pub fn process_complete_move(
        &mut self,
        move_ix: usize,
        player_color: Color,
        full_move: &Pair<Rule>,
    ) -> Result<String, MoveError> {
        let move_or_castle = full_move
            .clone()
            .into_inner()
            .next()
            .ok_or(MoveError::IllegalMovement)?;
        match move_or_castle.as_rule() {
            Rule::move_piece => {
                let mut movement = PieceMove::from_rule(
                    move_or_castle
                        .into_inner()
                        .next()
                        .ok_or(MoveError::IllegalMovement)?,
                );
                movement.color = player_color;
                let _ = move_ix;
                return self.infer_move(&mut movement);
            }
            Rule::castle_kingside => {
                let (from, to) = match player_color {
                    Color::White => (
                        Square::from_index(4).unwrap(),
                        Square::from_index(6).unwrap(),
                    ),
                    Color::Black => (
                        Square::from_index(60).unwrap(),
                        Square::from_index(62).unwrap(),
                    ),
                };
                let mv = Move::with_kind(from, to, MoveKind::CastleKingside);
                self.board = self.board.apply_move(mv)?;
                return Ok(String::new());
            }
            Rule::castle_queenside => {
                let (from, to) = match player_color {
                    Color::White => (
                        Square::from_index(4).unwrap(),
                        Square::from_index(2).unwrap(),
                    ),
                    Color::Black => (
                        Square::from_index(60).unwrap(),
                        Square::from_index(58).unwrap(),
                    ),
                };
                let mv = Move::with_kind(from, to, MoveKind::CastleQueenside);
                self.board = self.board.apply_move(mv)?;
                return Ok(String::new());
            }
            _ => {}
        }
        Ok(String::new())
    }

    fn infer_move(&mut self, movement: &mut PieceMove) -> Result<String, MoveError> {
        let mut available: Vec<Square> = Vec::new();
        for i in 0u8..64 {
            let sq = Square::from_index(i).unwrap();
            if let Some(p) = self.board.board().get(sq) {
                if p.color == movement.color && p.kind == movement.piece {
                    if let Some(r) = movement.row_disambiguator {
                        if sq.rank().index() != r {
                            continue;
                        }
                    }
                    if let Some(c) = movement.col_disambiguator {
                        if sq.file().index() != c {
                            continue;
                        }
                    }
                    available.push(sq);
                }
            }
        }

        if available.is_empty() {
            return Err(MoveError::NoPieceOnOrigin);
        }

        let target = movement.target_square();
        let mut possible: Vec<Move> = Vec::new();
        for from in available {
            for cand in self.board.legal_moves_from(from) {
                if cand.to != target {
                    continue;
                }
                if let Some(promo) = movement.promotion {
                    match cand.kind {
                        MoveKind::Promotion(p) if p == promo => {}
                        _ => continue,
                    }
                }
                possible.push(cand);
            }
        }

        match possible.len() {
            0 => Err(MoveError::IllegalMovement),
            1 => {
                let mv = possible[0];
                self.board = self.board.apply_move(mv)?;
                Ok(String::new())
            }
            _ => Err(MoveError::IllegalMovement),
        }
    }
}
