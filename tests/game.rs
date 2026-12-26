use ajedrez::{
    Board, CastlingRights, Color, Game, GameResult, Move, MoveKind, Piece, PieceKind, Position,
    Square,
};

fn sq(s: &str) -> Square {
    s.parse().unwrap()
}

#[test]
fn make_and_undo_roundtrip() {
    let mut game = Game::new();
    let mv = Move::with_kind(sq("e2"), sq("e4"), MoveKind::DoublePawnPush);
    game.make_move(mv).unwrap();
    assert_eq!(game.ply(), 1);
    let undone = game.undo().unwrap();
    assert_eq!(undone, mv);
    assert_eq!(game.ply(), 0);
    assert_eq!(game.current(), &Position::initial());
    assert!(game.undo().is_none());
}

#[test]
fn illegal_move_leaves_state() {
    let mut game = Game::new();
    let mv = Move::with_kind(sq("e2"), sq("e5"), MoveKind::Normal);
    let before_ply = game.ply();
    let before_current = *game.current();
    assert!(game.make_move(mv).is_err());
    assert_eq!(game.ply(), before_ply);
    assert_eq!(*game.current(), before_current);
    assert!(game.moves().is_empty());
}

#[test]
fn repetition_detection_threefold() {
    let mut game = Game::new();
    // Return to the initial position three times.
    for _ in 0..2 {
        game.make_move(Move::with_kind(sq("g1"), sq("f3"), MoveKind::Normal))
            .unwrap();
        game.make_move(Move::with_kind(sq("g8"), sq("f6"), MoveKind::Normal))
            .unwrap();
        game.make_move(Move::with_kind(sq("f3"), sq("g1"), MoveKind::Normal))
            .unwrap();
        game.make_move(Move::with_kind(sq("f6"), sq("g8"), MoveKind::Normal))
            .unwrap();
    }
    assert!(game.is_repetition());
    assert_eq!(
        game.result(),
        Some(GameResult::Draw(ajedrez::DrawReason::Repetition))
    );
}

#[test]
fn result_checkmate() {
    let mut game = Game::new();
    game.make_move(Move::with_kind(sq("f2"), sq("f3"), MoveKind::Normal))
        .unwrap();
    game.make_move(Move::with_kind(
        sq("e7"),
        sq("e5"),
        MoveKind::DoublePawnPush,
    ))
    .unwrap();
    game.make_move(Move::with_kind(
        sq("g2"),
        sq("g4"),
        MoveKind::DoublePawnPush,
    ))
    .unwrap();
    game.make_move(Move::with_kind(sq("d8"), sq("h4"), MoveKind::Normal))
        .unwrap();
    assert_eq!(game.result(), Some(GameResult::Win(Color::Black)));
}

#[test]
fn result_insufficient_material() {
    let mut board = Board::empty();
    board.set(sq("e1"), Piece::new(Color::White, PieceKind::King));
    board.set(sq("e8"), Piece::new(Color::Black, PieceKind::King));
    let pos = Position::new(board, Color::White, CastlingRights::NONE, None, 0, 1).unwrap();
    let game = Game::from_position(pos);
    assert_eq!(
        game.result(),
        Some(GameResult::Draw(ajedrez::DrawReason::InsufficientMaterial))
    );
}

#[test]
fn ply_count() {
    let mut game = Game::new();
    assert_eq!(game.ply(), 0);
    game.make_move(Move::with_kind(
        sq("e2"),
        sq("e4"),
        MoveKind::DoublePawnPush,
    ))
    .unwrap();
    assert_eq!(game.ply(), 1);
    game.make_move(Move::with_kind(
        sq("e7"),
        sq("e5"),
        MoveKind::DoublePawnPush,
    ))
    .unwrap();
    assert_eq!(game.ply(), 2);
}
