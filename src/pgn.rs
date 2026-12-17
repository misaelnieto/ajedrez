use log::warn;
use std::collections::HashMap;
use std::fmt::Write;

use pest::iterators::Pair;
use pest::Parser;
use pest_derive::Parser;

use crate::fen::INITIAL_FEN_BOARD;
use crate::PieceType::{Bishop, King, Knight, Pawn, Queen, Rook};
use crate::{
    rank_to_index, BoardAsFEN, ChessBoard, ChessMove, ChessMoveError, Color, FENStringParsing,
    File2Index, Move, PieceType,
};

#[derive(Parser)]
#[grammar = "pgn.pest"]
struct PGNParser;

pub struct PieceMove<'a> {
    piece: PieceType,
    color: Color,
    from_row: i8,
    from_col: i8,
    to_row: i8,
    to_col: i8,
    /// zero based index row disambiguator
    row_disambiguator: i8,
    /// zero based index column disambiguator
    col_disambiguator: i8,
    /// Piece to promote to, if this is a promotion move.
    promotion: Option<PieceType>,

    // Fields are useful for debugging purposes
    #[allow(dead_code)]
    rule: Rule,
    #[allow(dead_code)]
    as_str: &'a str,
    #[allow(dead_code)]
    move_ix: usize,
}

impl PieceMove<'_> {
    pub fn from_rule(parsed_move: Pair<Rule>) -> PieceMove {
        let mut mp = PieceMove {
            piece: PieceType::Pawn,
            color: Color::White,
            from_row: -1,
            from_col: -1,
            to_row: -1,
            to_col: -1,
            row_disambiguator: -1,
            col_disambiguator: -1,
            promotion: None,
            rule: parsed_move.as_rule(),
            as_str: parsed_move.as_str(),
            move_ix: 0,
        };

        for part in parsed_move.into_inner() {
            match part.as_rule() {
                Rule::piece => {
                    mp.piece = match part.as_str() {
                        "K" => King,
                        "Q" => Queen,
                        "R" => Rook,
                        "B" => Bishop,
                        "N" => Knight,
                        _ => Pawn,
                    }
                }
                Rule::disambiguator | Rule::from_file | Rule::files => {
                    let text = part.as_str();
                    if let Ok(col) = text.file_to_zero_base_index() {
                        mp.col_disambiguator = col as i8;
                    } else if let Ok(rank) = text.parse::<usize>() {
                        mp.row_disambiguator = rank_to_index(rank) as i8;
                    } else {
                        warn!("Ignoring invalid disambiguator: {}", text);
                    }
                }
                Rule::to_file => {
                    mp.to_col = part.as_str().file_to_zero_base_index().unwrap() as i8;
                }
                Rule::to_rank | Rule::promoted_ranks => {
                    mp.to_row = rank_to_index(part.as_str().parse::<usize>().unwrap()) as i8;
                }
                Rule::promoted_piece => {
                    mp.promotion = match part.as_str() {
                        "Q" => Some(Queen),
                        "R" => Some(Rook),
                        "B" => Some(Bishop),
                        "N" => Some(Knight),
                        _ => None,
                    };
                }
                _ => {
                    warn!("Ignoring unexpected PGN rule {:?}", part.as_rule());
                }
            }
        }
        mp
    }
}

pub struct PGNGame<'a> {
    board: ChessBoard,
    metadata: HashMap<String, String>,
    game_result: String,
    moves: Vec<Pair<'a, Rule>>,
}

impl<'a> PGNGame<'a> {
    pub fn new(pgn_str: &'a str) -> Option<PGNGame<'a>> {
        let parsed_pgn = PGNParser::parse(Rule::game, pgn_str).ok()?.next()?;
        let mut g = PGNGame {
            board: INITIAL_FEN_BOARD
                .parse_fen()
                .expect("Error parsing initial FEN board"),
            metadata: HashMap::new(),
            game_result: String::new(),
            moves: Vec::new(),
        };

        for child_node in parsed_pgn.into_inner() {
            match child_node.as_rule() {
                Rule::metadata_block => {
                    let mut inner_pairs = child_node.into_inner();
                    let key = inner_pairs.next().unwrap().as_str().to_string();
                    let value = inner_pairs.next().unwrap().as_str().to_string();
                    g.metadata.insert(key, value);
                }
                Rule::game_result => {
                    g.game_result = child_node.as_str().to_string();
                }
                Rule::move_list => {
                    g.moves.extend(child_node.into_inner());
                }
                _ => {
                    warn!("Ignoring rule {:?}", child_node.as_rule());
                }
            }
        }

        Some(g)
    }

    pub fn play(mut self) {
        println!("---------------------------------------------");
        println!("| Game metadata                              ");
        for (key, value) in &self.metadata {
            println!("| {: <20} | {: <10}", key, value);
        }

        println!("---------------------------------------------");
        println!("| Game starts!                               ");
        for ix in 0..self.moves.len() {
            // Access the full_move by index. Clone it to avoid borrowing issues.
            let full_move = self.moves[ix].clone();
            println!(
                "{}",
                self.process_move_pair(&full_move)
                    .expect("Full move should be valid")
            );
            println!("{}", self.board.as_str());
        }

        println!("---------------------------------------------");
        println!("| Game Result: {}", self.game_result);
        println!("---------------------------------------------");
    }

    /// Plays every move in the game without printing anything.
    ///
    /// Returns an error at the first move that cannot be applied.
    pub fn play_silently(&mut self) -> Result<(), ChessMoveError> {
        for ix in 0..self.moves.len() {
            // Clone the move pair to avoid borrowing issues.
            let full_move = self.moves[ix].clone();
            self.process_move_pair(&full_move)?;
        }
        Ok(())
    }

    /// Returns the parsed PGN metadata tags.
    pub fn metadata(&self) -> &HashMap<String, String> {
        &self.metadata
    }

    /// Returns the game result tag (e.g. `1-0`, `0-1` or `1/2-1/2`).
    pub fn game_result(&self) -> &str {
        &self.game_result
    }

    /// Returns the number of move pairs (full moves) parsed from the PGN.
    pub fn moves_count(&self) -> usize {
        self.moves.len()
    }

    /// Returns the current board state.
    pub fn board(&self) -> &ChessBoard {
        &self.board
    }

    /// Returns the current board state as a FEN string.
    pub fn as_fen(&self) -> String {
        self.board.as_fen()
    }

    pub fn process_move_pair(&mut self, move_pair: &Pair<Rule>) -> Result<String, ChessMoveError> {
        let mut move_number: usize = 0;
        let mut log_str = String::new();
        for mv in move_pair.clone().into_inner() {
            match mv.as_rule() {
                Rule::move_number => {
                    move_number = mv
                        .as_str()
                        .parse()
                        .expect("move_number should be an integer");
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
                _ => {
                    warn!(
                        "Ignoring rule {:?} while processing move_pair",
                        mv.as_rule()
                    )
                }
            }
        }
        Ok(log_str)
    }

    pub fn process_complete_move(
        &mut self,
        move_ix: usize,
        player_color: Color,
        full_move: &Pair<Rule>,
    ) -> Result<String, ChessMoveError> {
        let move_or_castle = full_move
            .clone()
            .into_inner()
            .next()
            .expect("Unexpected empty rule pair");
        match move_or_castle.as_rule() {
            Rule::move_piece => {
                let mut movement = PieceMove::from_rule(
                    move_or_castle
                        .into_inner()
                        .next()
                        .expect("Unexpected empty rule pair"),
                );
                movement.color = player_color;
                movement.move_ix = move_ix;
                return self.infer_move(&mut movement);
            }
            Rule::castle_kingside => {
                return self.board.castle(player_color, ChessMove::CastleKingside)
            }
            Rule::castle_queenside => {
                return self.board.castle(player_color, ChessMove::CastleQueenside)
            }
            _ => {}
        }
        Ok(String::new())
    }

    fn infer_move(&mut self, movement: &mut PieceMove) -> Result<String, ChessMoveError> {
        let available_pieces = self.board.find_pieces(movement.piece, movement.color);
        let mut available_pieces: Vec<(usize, usize)> = available_pieces
            .into_iter()
            .filter(|sq| {
                (movement.row_disambiguator < 0 || sq.row == movement.row_disambiguator as usize)
                    && (movement.col_disambiguator < 0
                        || sq.col == movement.col_disambiguator as usize)
            })
            .map(|sq| (sq.row, sq.col))
            .collect();

        // Fail early
        if available_pieces.is_empty() {
            return Err(ChessMoveError::StartPieceMissing);
        }

        let target = (movement.to_row as usize, movement.to_col as usize);
        let mut possible_moves: Vec<Move> = Vec::new();
        for from in available_pieces.drain(..) {
            for candidate in self.board.generate_legal_moves(from) {
                if candidate.to != target {
                    continue;
                }
                if let Some(promotion) = movement.promotion {
                    if candidate.promotion != Some(promotion) {
                        continue;
                    }
                }
                possible_moves.push(candidate);
            }
        }

        match possible_moves.len() {
            0 => Err(ChessMoveError::InvalidMove),
            1 => {
                let mv = possible_moves[0];
                movement.from_row = mv.from.0 as i8;
                movement.from_col = mv.from.1 as i8;
                self.board.move_piece(mv)
            }
            _ => Err(ChessMoveError::TooManyPossibleMoves),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_piece_move_numeric_disambiguator() {
        let white_move = PGNParser::parse(Rule::white_move, "R1a3")
            .expect("should parse")
            .next()
            .unwrap();
        let move_piece = white_move.into_inner().next().unwrap();
        let parsed_move = move_piece.into_inner().next().unwrap();
        let movement = PieceMove::from_rule(parsed_move);
        assert_eq!(movement.piece, PieceType::Rook);
        // "1" is rank 1, i.e. zero-based row 7.
        assert_eq!(movement.row_disambiguator, 7);
        assert_eq!(movement.to_col, 0);
        // "3" is rank 3, i.e. zero-based row 5.
        assert_eq!(movement.to_row, 5);
    }
}
