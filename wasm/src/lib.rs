use ajedrez::core::Game as CoreGame;
use ajedrez::{ascii, Color, Move, MoveKind, Position, PromotionPiece, Square};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Game {
    game: CoreGame,
}

fn js_err<E: std::fmt::Display>(err: E) -> JsValue {
    JsValue::from_str(&err.to_string())
}

#[wasm_bindgen]
impl Game {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Game {
        console_error_panic_hook::set_once();
        Game {
            game: CoreGame::new(),
        }
    }

    pub fn from_fen(fen: &str) -> Result<Game, JsValue> {
        console_error_panic_hook::set_once();
        let pos = Position::from_fen(fen).map_err(js_err)?;
        Ok(Game {
            game: CoreGame::from_position(pos),
        })
    }

    pub fn fen(&self) -> String {
        self.game.current().to_fen()
    }

    pub fn ascii(&self) -> String {
        ascii(self.game.current())
    }

    pub fn turn(&self) -> String {
        match self.game.current().side_to_move() {
            Color::White => "white".to_string(),
            Color::Black => "black".to_string(),
        }
    }

    /// Makes a move using algebraic squares like "e2", "e4".
    /// Returns a human-readable description of the move.
    pub fn make_move(&mut self, from: &str, to: &str) -> Result<String, JsValue> {
        let from_sq = from.parse::<Square>().map_err(js_err)?;
        let to_sq = to.parse::<Square>().map_err(js_err)?;

        let candidates: Vec<Move> = self
            .game
            .current()
            .legal_moves_from(from_sq)
            .into_iter()
            .filter(|m| m.to == to_sq)
            .collect();

        if candidates.is_empty() {
            return Err(JsValue::from_str("No legal move for the given squares"));
        }

        // Prefer queen promotion when unspecified.
        let mv = candidates
            .iter()
            .copied()
            .find(|m| matches!(m.kind, MoveKind::Promotion(PromotionPiece::Queen)))
            .unwrap_or(candidates[0]);

        self.game.make_move(mv).map_err(js_err)?;
        Ok(format!("{}{}", from, to))
    }

    /// Returns legal destination squares for the piece at `from` (e.g. "e2").
    pub fn legal_moves(&self, from: &str) -> Result<Vec<String>, JsValue> {
        let from_sq = from.parse::<Square>().map_err(js_err)?;
        let moves = self.game.current().legal_moves_from(from_sq);
        let mut out = Vec::with_capacity(moves.len());
        for mv in moves {
            out.push(mv.to.to_string());
        }
        Ok(out)
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}
