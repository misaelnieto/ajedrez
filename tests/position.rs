use ajedrez::{Board, CastlingRights, Color, Piece, PieceKind, Position, PositionError, Square};

#[test]
fn initial_position() {
    let p = Position::initial();
    assert_eq!(p.side_to_move(), Color::White);
    assert_eq!(p.fullmove_number(), 1);
    assert_eq!(p.halfmove_clock(), 0);
    assert!(p.en_passant().is_none());
    assert_eq!(p.board().count(Color::White, PieceKind::Pawn), 8);
    assert_eq!(p.board().count(Color::Black, PieceKind::Pawn), 8);
}

#[test]
fn missing_white_king() {
    let board = Board::empty();
    let err = Position::new(board, Color::White, CastlingRights::NONE, None, 0, 1).unwrap_err();
    assert_eq!(err, PositionError::MissingWhiteKing);
}

#[test]
fn pawn_on_back_rank() {
    let mut board = Board::empty();
    board.set(
        Square::from_index(4).unwrap(),
        Piece::new(Color::Black, PieceKind::King),
    );
    board.set(
        Square::from_index(60).unwrap(),
        Piece::new(Color::White, PieceKind::King),
    );
    board.set(
        Square::from_index(0).unwrap(),
        Piece::new(Color::White, PieceKind::Pawn),
    );
    let err = Position::new(board, Color::White, CastlingRights::NONE, None, 0, 1).unwrap_err();
    assert_eq!(err, PositionError::PawnOnBackRank);
}

#[test]
fn zero_fullmove() {
    let mut board = Board::empty();
    board.set(
        Square::from_index(4).unwrap(),
        Piece::new(Color::Black, PieceKind::King),
    );
    board.set(
        Square::from_index(60).unwrap(),
        Piece::new(Color::White, PieceKind::King),
    );
    let err = Position::new(board, Color::White, CastlingRights::NONE, None, 0, 0).unwrap_err();
    assert_eq!(err, PositionError::InvalidFullmoveNumber);
}

#[test]
fn side_not_to_move_in_check_rejected() {
    // White to move, but a white rook attacks the black king: black (not to move) in check.
    let mut board = Board::empty();
    board.set(
        Square::from_index(4).unwrap(),
        Piece::new(Color::Black, PieceKind::King),
    );
    board.set(
        Square::from_index(60).unwrap(),
        Piece::new(Color::White, PieceKind::King),
    );
    board.set(
        Square::from_index(44).unwrap(),
        Piece::new(Color::White, PieceKind::Rook),
    ); // e4? attacks e8
       // rook on e4 attacks black king on e8 along file
    let err = Position::new(board, Color::White, CastlingRights::NONE, None, 0, 1).unwrap_err();
    assert_eq!(err, PositionError::SideToMoveInCheck);
}
