use ajedrez::{Color, Move, MoveError, MoveKind, PieceKind, Position, Square};

fn sq(s: &str) -> Square {
    s.parse().unwrap()
}

#[test]
fn normal_move_does_not_mutate_original() {
    let pos = Position::initial();
    let mv = Move::with_kind(sq("e2"), sq("e4"), MoveKind::DoublePawnPush);
    let new = pos.apply_move(mv).unwrap();
    assert_ne!(pos, new);
    assert_eq!(pos.board().get(sq("e2")).unwrap().kind, PieceKind::Pawn);
    assert!(new.board().get(sq("e4")).is_some());
    assert!(new.board().get(sq("e2")).is_none());
}

#[test]
fn basic_capture() {
    // White pawn on e4, black pawn on d5
    let pos = Position::initial();
    // play e4
    let pos = pos
        .apply_move(Move::with_kind(
            sq("e2"),
            sq("e4"),
            MoveKind::DoublePawnPush,
        ))
        .unwrap();
    // black plays d5
    let pos = pos
        .apply_move(Move::with_kind(
            sq("d7"),
            sq("d5"),
            MoveKind::DoublePawnPush,
        ))
        .unwrap();
    // white captures exd5
    let new = pos
        .apply_move(Move::with_kind(sq("e4"), sq("d5"), MoveKind::Capture))
        .unwrap();
    assert!(new.board().get(sq("d5")).is_some());
    assert_eq!(new.board().get(sq("d5")).unwrap().color, Color::White);
    assert!(new.board().get(sq("e4")).is_none());
}

#[test]
fn wrong_side() {
    let pos = Position::initial();
    let mv = Move::new(sq("e7"), sq("e5"));
    assert_eq!(
        pos.apply_move(mv).unwrap_err(),
        MoveError::OpponentPieceOnOrigin
    );
}

#[test]
fn empty_origin() {
    let pos = Position::initial();
    let mv = Move::new(sq("e4"), sq("e5"));
    assert_eq!(pos.apply_move(mv).unwrap_err(), MoveError::NoPieceOnOrigin);
}

#[test]
fn own_piece_destination() {
    let pos = Position::initial();
    let mv = Move::new(sq("a1"), sq("a2"));
    assert_eq!(pos.apply_move(mv).unwrap_err(), MoveError::InvalidMoveKind);
}

#[test]
fn pawn_double_push_sets_en_passant() {
    let pos = Position::initial();
    let new = pos
        .apply_move(Move::with_kind(
            sq("e2"),
            sq("e4"),
            MoveKind::DoublePawnPush,
        ))
        .unwrap();
    assert_eq!(new.en_passant(), Some(sq("e3")));
}

#[test]
fn en_passant_capture() {
    let pos = Position::initial();
    let pos = pos
        .apply_move(Move::with_kind(
            sq("e2"),
            sq("e4"),
            MoveKind::DoublePawnPush,
        ))
        .unwrap();
    let pos = pos
        .apply_move(Move::with_kind(sq("a7"), sq("a6"), MoveKind::Normal))
        .unwrap(); // dummy
    let pos = pos
        .apply_move(Move::with_kind(sq("e4"), sq("e5"), MoveKind::Normal))
        .unwrap();
    let pos = pos
        .apply_move(Move::with_kind(
            sq("d7"),
            sq("d5"),
            MoveKind::DoublePawnPush,
        ))
        .unwrap();
    // white en passant exd6
    let new = pos
        .apply_move(Move::with_kind(sq("e5"), sq("d6"), MoveKind::EnPassant))
        .unwrap();
    assert!(new.board().get(sq("d6")).is_some());
    assert!(new.board().get(sq("d5")).is_none());
    assert!(new.en_passant().is_none());
}

#[test]
fn promotion_defaults_not_allowed_missing() {
    // pawn reaches last rank without promotion -> MissingPromotion
    let mut board = ajedrez::Board::empty();
    board.set(sq("a7"), ajedrez::Piece::new(Color::White, PieceKind::Pawn));
    board.set(sq("e1"), ajedrez::Piece::new(Color::White, PieceKind::King));
    board.set(sq("e8"), ajedrez::Piece::new(Color::Black, PieceKind::King));
    let pos = Position::new(
        board,
        Color::White,
        ajedrez::CastlingRights::NONE,
        None,
        0,
        1,
    )
    .unwrap();
    let mv = Move::new(sq("a7"), sq("a8"));
    assert_eq!(pos.apply_move(mv).unwrap_err(), MoveError::MissingPromotion);
}

#[test]
fn promotion_choice() {
    let mut board = ajedrez::Board::empty();
    board.set(sq("a7"), ajedrez::Piece::new(Color::White, PieceKind::Pawn));
    board.set(sq("e1"), ajedrez::Piece::new(Color::White, PieceKind::King));
    board.set(sq("e8"), ajedrez::Piece::new(Color::Black, PieceKind::King));
    let pos = Position::new(
        board,
        Color::White,
        ajedrez::CastlingRights::NONE,
        None,
        0,
        1,
    )
    .unwrap();
    let mv = Move::with_kind(
        sq("a7"),
        sq("a8"),
        MoveKind::Promotion(ajedrez::PromotionPiece::Rook),
    );
    let new = pos.apply_move(mv).unwrap();
    assert_eq!(new.board().get(sq("a8")).unwrap().kind, PieceKind::Rook);
}

#[test]
fn castling_kingside() {
    let mut board = ajedrez::Board::empty();
    board.set(sq("e1"), ajedrez::Piece::new(Color::White, PieceKind::King));
    board.set(sq("h1"), ajedrez::Piece::new(Color::White, PieceKind::Rook));
    board.set(sq("e8"), ajedrez::Piece::new(Color::Black, PieceKind::King));
    let pos = Position::new(
        board,
        Color::White,
        ajedrez::CastlingRights::new(true, false, false, false),
        None,
        0,
        1,
    )
    .unwrap();
    let new = pos
        .apply_move(Move::with_kind(
            sq("e1"),
            sq("g1"),
            MoveKind::CastleKingside,
        ))
        .unwrap();
    assert_eq!(new.board().get(sq("g1")).unwrap().kind, PieceKind::King);
    assert_eq!(new.board().get(sq("f1")).unwrap().kind, PieceKind::Rook);
    assert!(!new
        .castling()
        .can(Color::White, ajedrez::CastlingSide::Kingside));
}

#[test]
fn castling_blocked_by_piece() {
    let mut board = ajedrez::Board::empty();
    board.set(sq("e1"), ajedrez::Piece::new(Color::White, PieceKind::King));
    board.set(sq("h1"), ajedrez::Piece::new(Color::White, PieceKind::Rook));
    board.set(
        sq("f1"),
        ajedrez::Piece::new(Color::White, PieceKind::Bishop),
    );
    board.set(sq("e8"), ajedrez::Piece::new(Color::Black, PieceKind::King));
    let pos = Position::new(
        board,
        Color::White,
        ajedrez::CastlingRights::new(true, false, false, false),
        None,
        0,
        1,
    )
    .unwrap();
    let mv = Move::with_kind(sq("e1"), sq("g1"), MoveKind::CastleKingside);
    assert_eq!(
        pos.apply_move(mv).unwrap_err(),
        MoveError::CastlingNotAllowed
    );
}

#[test]
fn pinned_piece_cannot_move() {
    // White rook on e2 pinned to king by black rook on e8
    let mut board = ajedrez::Board::empty();
    board.set(sq("e1"), ajedrez::Piece::new(Color::White, PieceKind::King));
    board.set(sq("e2"), ajedrez::Piece::new(Color::White, PieceKind::Rook));
    board.set(sq("e8"), ajedrez::Piece::new(Color::Black, PieceKind::Rook));
    board.set(sq("a8"), ajedrez::Piece::new(Color::Black, PieceKind::King));
    let pos = Position::new(
        board,
        Color::White,
        ajedrez::CastlingRights::NONE,
        None,
        0,
        1,
    )
    .unwrap();
    let mv = Move::new(sq("e2"), sq("a2"));
    assert_eq!(
        pos.apply_move(mv).unwrap_err(),
        MoveError::LeavesKingInCheck
    );
}

#[test]
fn leaves_king_in_check() {
    let mut board = ajedrez::Board::empty();
    board.set(sq("e1"), ajedrez::Piece::new(Color::White, PieceKind::King));
    board.set(sq("e8"), ajedrez::Piece::new(Color::Black, PieceKind::Rook));
    board.set(sq("a8"), ajedrez::Piece::new(Color::Black, PieceKind::King));
    let pos = Position::new(
        board,
        Color::White,
        ajedrez::CastlingRights::NONE,
        None,
        0,
        1,
    )
    .unwrap();
    let mv = Move::new(sq("e1"), sq("e2"));
    assert_eq!(
        pos.apply_move(mv).unwrap_err(),
        MoveError::LeavesKingInCheck
    );
}

#[test]
fn halfmove_clock_reset_on_capture() {
    let mut board = ajedrez::Board::empty();
    board.set(sq("e1"), ajedrez::Piece::new(Color::White, PieceKind::King));
    board.set(sq("d4"), ajedrez::Piece::new(Color::White, PieceKind::Rook));
    board.set(sq("d5"), ajedrez::Piece::new(Color::Black, PieceKind::Pawn));
    board.set(sq("e8"), ajedrez::Piece::new(Color::Black, PieceKind::King));
    let pos = Position::new(
        board,
        Color::White,
        ajedrez::CastlingRights::NONE,
        None,
        5,
        1,
    )
    .unwrap();
    let new = pos
        .apply_move(Move::with_kind(sq("d4"), sq("d5"), MoveKind::Capture))
        .unwrap();
    assert_eq!(new.halfmove_clock(), 0);
}

#[test]
fn fullmove_increments_after_black() {
    let pos = Position::initial();
    let pos = pos
        .apply_move(Move::with_kind(
            sq("e2"),
            sq("e4"),
            MoveKind::DoublePawnPush,
        ))
        .unwrap();
    assert_eq!(pos.fullmove_number(), 1);
    let pos = pos
        .apply_move(Move::with_kind(
            sq("e7"),
            sq("e5"),
            MoveKind::DoublePawnPush,
        ))
        .unwrap();
    assert_eq!(pos.fullmove_number(), 2);
}
