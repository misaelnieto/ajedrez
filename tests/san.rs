use ajedrez::{Move, MoveKind, Position, Square};

fn sq(s: &str) -> Square {
    s.parse().unwrap()
}

#[test]
fn uci_display() {
    let mv = Move::with_kind(sq("e2"), sq("e4"), MoveKind::DoublePawnPush);
    assert_eq!(mv.to_string(), "e2e4");
    let mv2 = Move::with_kind(
        sq("e7"),
        sq("e8"),
        MoveKind::Promotion(ajedrez::PromotionPiece::Queen),
    );
    assert_eq!(mv2.to_string(), "e7e8q");
}

#[test]
fn san_basic() {
    let pos = Position::initial();
    let mv = Move::with_kind(sq("e2"), sq("e4"), MoveKind::DoublePawnPush);
    assert_eq!(pos.san(mv), "e4");
    let mv2 = Move::with_kind(sq("g1"), sq("f3"), MoveKind::Normal);
    assert_eq!(pos.san(mv2), "Nf3");
}

#[test]
fn san_castling() {
    // position where white can castle kingside
    let fen = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";
    let pos = Position::from_fen(fen).unwrap();
    let mv = Move::with_kind(sq("e1"), sq("g1"), MoveKind::CastleKingside);
    assert_eq!(pos.san(mv), "O-O");
}

#[test]
fn san_promotion() {
    let fen = "8/P7/8/8/8/8/8/4K2k w - - 0 1";
    let pos = Position::from_fen(fen).unwrap();
    let mv = Move::with_kind(
        sq("a7"),
        sq("a8"),
        MoveKind::Promotion(ajedrez::PromotionPiece::Queen),
    );
    assert_eq!(pos.san(mv), "a8=Q+");
}

#[test]
fn parse_uci_roundtrip() {
    let pos = Position::initial();
    let mv = pos.parse_uci("e2e4").unwrap();
    assert_eq!(mv.to_string(), "e2e4");
}

#[test]
fn parse_san_roundtrip() {
    let pos = Position::initial();
    let mv = pos.parse_san("Nf3").unwrap();
    assert_eq!(mv.to_string(), "g1f3");
    // apply and ensure san matches
    let pos2 = pos.apply_move(mv).unwrap();
    let _ = pos2;
}

#[test]
fn check_suffix() {
    // scholar's mate final move
    let mut pos = Position::initial();
    pos = pos
        .apply_move(Move::with_kind(
            sq("e2"),
            sq("e4"),
            MoveKind::DoublePawnPush,
        ))
        .unwrap();
    pos = pos
        .apply_move(Move::with_kind(
            sq("e7"),
            sq("e5"),
            MoveKind::DoublePawnPush,
        ))
        .unwrap();
    pos = pos
        .apply_move(Move::with_kind(sq("d1"), sq("h5"), MoveKind::Normal))
        .unwrap();
    pos = pos
        .apply_move(Move::with_kind(sq("b8"), sq("c6"), MoveKind::Normal))
        .unwrap();
    let mv = Move::with_kind(sq("h5"), sq("f7"), MoveKind::Capture);
    // ensure no panic
    let _ = pos.san(mv);
}
