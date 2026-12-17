use std::str::FromStr;

use ajedrez::{pos_from_str, ChessBoard, Move, INITIAL_FEN_BOARD};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Game {
    board: ChessBoard,
}

fn js_err<E: std::fmt::Display>(err: E) -> JsValue {
    JsValue::from_str(&err.to_string())
}

#[wasm_bindgen]
impl Game {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Game {
        console_error_panic_hook::set_once();
        let board = ChessBoard::from_str(INITIAL_FEN_BOARD).expect("initial FEN should be valid");
        Game { board }
    }

    pub fn from_fen(fen: &str) -> Result<Game, JsValue> {
        console_error_panic_hook::set_once();
        let board = ChessBoard::from_str(fen).map_err(js_err)?;
        Ok(Game { board })
    }

    pub fn fen(&self) -> String {
        use ajedrez::BoardAsFEN;
        self.board.as_fen()
    }

    pub fn ascii(&self) -> String {
        self.board.as_str()
    }

    pub fn turn(&self) -> String {
        match self.board.active_color {
            ajedrez::Color::White => "white".to_string(),
            ajedrez::Color::Black => "black".to_string(),
        }
    }

    /// Makes a move using algebraic squares like "e2", "e4".
    /// Returns a human-readable description of the move.
    pub fn make_move(&mut self, from: &str, to: &str) -> Result<String, JsValue> {
        let from = pos_from_str(from).map_err(js_err)?;
        let to = pos_from_str(to).map_err(js_err)?;
        let mv = Move::new(from, to);
        self.board
            .move_piece(mv)
            .map_err(|e| JsValue::from_str(&format!("{e:?}")))
    }

    /// Returns legal destination squares for the piece at `from` (e.g. "e2").
    ///
    /// Uses the engine's full legal move generator, including king-safety
    /// filtering, castling, en passant and promotions.
    pub fn legal_moves(&self, from: &str) -> Result<Vec<String>, JsValue> {
        let from_pos = pos_from_str(from).map_err(js_err)?;
        self.board
            .get_piece_0(from_pos.0, from_pos.1)
            .ok_or_else(|| JsValue::from_str("No piece at source square"))?;

        let moves = self.board.generate_legal_moves(from_pos);

        let mut out = Vec::with_capacity(moves.len());
        for mv in moves {
            let rank = (ajedrez::BOARD_SIZE - mv.to.0) as u8;
            let file = (b'a' + mv.to.1 as u8) as char;
            out.push(format!("{file}{rank}"));
        }
        Ok(out)
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}
