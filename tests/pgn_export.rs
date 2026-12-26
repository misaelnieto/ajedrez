use ajedrez::PGNGame;

#[test]
fn export_roundtrip() {
    let input = "1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 {Ruy Lopez} 1-0";
    let mut game = PGNGame::new(input).unwrap();
    let out = game.to_pgn().unwrap();
    println!("EXPORTED:\n{}", out);
    assert!(out.contains("e4"));
    assert!(out.contains("Nf3"));
    assert!(out.contains("a6"));
    assert!(out.contains("Ruy Lopez"));
    assert!(out.contains("1-0"));
}
