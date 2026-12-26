use ajedrez::{ascii, highlighted, unicode, Position, Square};

#[test]
fn ascii_contains_back_rank() {
    let pos = Position::initial();
    let s = ascii(&pos);
    assert!(s.contains('R'));
    assert!(s.contains('r'));
}

#[test]
fn highlighted_equals_unicode_without_highlights() {
    let pos = Position::initial();
    assert_eq!(unicode(&pos), highlighted(&pos, &[]));
}

#[test]
fn highlighted_marks_square() {
    let pos = Position::initial();
    let sq: Square = "e2".parse().unwrap();
    let s = highlighted(&pos, &[sq]);
    assert!(s.contains("[♙]"));
}
