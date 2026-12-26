use ajedrez::{DrawReason, GameResult, Move, MoveKind, Position, Square};

fn sq(s: &str) -> Square {
    s.parse().unwrap()
}

#[test]
fn initial_legal_moves_count() {
    let pos = Position::initial();
    assert_eq!(pos.legal_moves().len(), 20);
    assert_eq!(pos.legal_moves_from(sq("e2")).len(), 2);
}

#[test]
fn en_passant_in_legal_moves() {
    let fen = "rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3";
    let pos = Position::from_fen(fen).unwrap();
    let mv = Move::with_kind(sq("e5"), sq("d6"), MoveKind::EnPassant);
    assert!(pos.legal_moves().contains(&mv));
}

#[test]
fn checkmate_detected() {
    let mut pos = Position::initial();
    pos = pos
        .apply_move(Move::with_kind(sq("f2"), sq("f3"), MoveKind::Normal))
        .unwrap();
    pos = pos
        .apply_move(Move::with_kind(
            sq("e7"),
            sq("e5"),
            MoveKind::DoublePawnPush,
        ))
        .unwrap();
    pos = pos
        .apply_move(Move::with_kind(
            sq("g2"),
            sq("g4"),
            MoveKind::DoublePawnPush,
        ))
        .unwrap();
    pos = pos
        .apply_move(Move::with_kind(sq("d8"), sq("h4"), MoveKind::Normal))
        .unwrap();
    assert!(pos.is_checkmate());
    assert!(!pos.is_stalemate());
}

#[test]
fn stalemate_detected() {
    let pos = Position::from_fen("k7/8/1Q6/8/8/8/8/7K b - - 0 1").unwrap();
    assert!(pos.is_stalemate());
    assert!(!pos.is_checkmate());
}

#[test]
fn fifty_move_rule() {
    let mut board = ajedrez::Board::empty();
    board.set(
        sq("e1"),
        ajedrez::Piece::new(ajedrez::Color::White, ajedrez::PieceKind::King),
    );
    board.set(
        sq("e8"),
        ajedrez::Piece::new(ajedrez::Color::Black, ajedrez::PieceKind::King),
    );
    let pos = ajedrez::Position::new(
        board,
        ajedrez::Color::White,
        ajedrez::CastlingRights::NONE,
        None,
        100,
        1,
    )
    .unwrap();
    assert!(pos.is_draw_by_fifty());
}

#[test]
fn insufficient_material_k_vs_k() {
    let mut board = ajedrez::Board::empty();
    board.set(
        sq("e1"),
        ajedrez::Piece::new(ajedrez::Color::White, ajedrez::PieceKind::King),
    );
    board.set(
        sq("e8"),
        ajedrez::Piece::new(ajedrez::Color::Black, ajedrez::PieceKind::King),
    );
    let pos = ajedrez::Position::new(
        board,
        ajedrez::Color::White,
        ajedrez::CastlingRights::NONE,
        None,
        0,
        1,
    )
    .unwrap();
    assert!(pos.is_insufficient_material());
    assert_eq!(
        pos.game_result(),
        Some(GameResult::Draw(DrawReason::InsufficientMaterial))
    );
}

#[test]
fn insufficient_material_bishops_same_color_dead() {
    let mut board = ajedrez::Board::empty();
    board.set(
        sq("e1"),
        ajedrez::Piece::new(ajedrez::Color::White, ajedrez::PieceKind::King),
    );
    board.set(
        sq("c1"),
        ajedrez::Piece::new(ajedrez::Color::White, ajedrez::PieceKind::Bishop),
    );
    board.set(
        sq("e8"),
        ajedrez::Piece::new(ajedrez::Color::Black, ajedrez::PieceKind::King),
    );
    board.set(
        sq("d8"),
        ajedrez::Piece::new(ajedrez::Color::Black, ajedrez::PieceKind::Bishop),
    );
    let pos = ajedrez::Position::new(
        board,
        ajedrez::Color::White,
        ajedrez::CastlingRights::NONE,
        None,
        0,
        1,
    )
    .unwrap();
    assert!(pos.is_insufficient_material());
}

#[test]
fn sufficient_material_bishops_opposite_colors() {
    let mut board = ajedrez::Board::empty();
    board.set(
        sq("e1"),
        ajedrez::Piece::new(ajedrez::Color::White, ajedrez::PieceKind::King),
    );
    board.set(
        sq("c1"),
        ajedrez::Piece::new(ajedrez::Color::White, ajedrez::PieceKind::Bishop),
    );
    board.set(
        sq("e8"),
        ajedrez::Piece::new(ajedrez::Color::Black, ajedrez::PieceKind::King),
    );
    board.set(
        sq("c8"),
        ajedrez::Piece::new(ajedrez::Color::Black, ajedrez::PieceKind::Bishop),
    );
    let pos = ajedrez::Position::new(
        board,
        ajedrez::Color::White,
        ajedrez::CastlingRights::NONE,
        None,
        0,
        1,
    )
    .unwrap();
    // c1 parity even, c8 parity: file2+rank7=9 odd -> opposite colors -> sufficient
    assert!(!pos.is_insufficient_material());
}

#[test]
fn sufficient_material_with_queen() {
    let mut board = ajedrez::Board::empty();
    board.set(
        sq("e1"),
        ajedrez::Piece::new(ajedrez::Color::White, ajedrez::PieceKind::King),
    );
    board.set(
        sq("d1"),
        ajedrez::Piece::new(ajedrez::Color::White, ajedrez::PieceKind::Queen),
    );
    board.set(
        sq("e8"),
        ajedrez::Piece::new(ajedrez::Color::Black, ajedrez::PieceKind::King),
    );
    let pos = ajedrez::Position::new(
        board,
        ajedrez::Color::White,
        ajedrez::CastlingRights::NONE,
        None,
        0,
        1,
    )
    .unwrap();
    assert!(!pos.is_insufficient_material());
}

#[test]
fn repetition_key_differs_by_side() {
    let pos = Position::initial();
    // side to move changes after a move, so the key must change.
    let mv = Move::with_kind(sq("e2"), sq("e4"), MoveKind::DoublePawnPush);
    let p2 = pos.apply_move(mv).unwrap();
    assert_ne!(pos.repetition_key(), p2.repetition_key());
}
