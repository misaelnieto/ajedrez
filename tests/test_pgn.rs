#[cfg(test)]
mod tests {
    use ajedrez::{ChessMoveError, Color, PGNGame, PieceType};
    use std::fs;

    fn load_pgn(filename: &str) -> String {
        fs::read_to_string(format!("tests/pgn_games/{filename}"))
            .unwrap_or_else(|e| panic!("Can't open {filename}: {e}"))
    }

    fn play_pgn(input: &str) -> PGNGame<'_> {
        let mut game = PGNGame::new(input).expect("PGN should parse");
        game.play_silently().expect("all moves should be valid");
        game
    }

    #[test]
    fn test_game1() {
        let input = load_pgn("game1.pgn");
        let game = play_pgn(&input);

        assert_eq!(game.moves_count(), 34);
        assert_eq!(game.game_result(), "1-0");
        assert_eq!(
            game.metadata().get("Event").map(String::as_str),
            Some("Rated Blitz game")
        );
        assert_eq!(
            game.metadata().get("White").map(String::as_str),
            Some("Ilya_Sh")
        );
        assert_eq!(
            game.metadata().get("Black").map(String::as_str),
            Some("Jlquilo")
        );
        assert_eq!(
            game.as_fen(),
            "8/3rkpp1/4p3/p1Q3PR/1p2q3/P1P3R1/1P3P1K/8 b - - 0 33"
        );
    }

    #[test]
    fn test_morphy_karl_isouard_1858() {
        let input = load_pgn("morphy_karl_isouard_1858.pgn");
        let game = play_pgn(&input);

        assert_eq!(game.moves_count(), 17);
        assert_eq!(game.game_result(), "1-0");
        assert_eq!(
            game.metadata().get("White").map(String::as_str),
            Some("Paul Morphy")
        );
        assert_eq!(
            game.metadata().get("Black").map(String::as_str),
            Some("Duke Karl / Count Isouard")
        );
        assert_eq!(
            game.as_fen(),
            "1n1Rkb1r/p4ppp/4q3/4p1B1/4P3/8/PPP2PPP/2K5 b k - 1 16"
        );
        // The mating rook is on d8, as expected after 17. Rd8#.
        assert_eq!(
            game.board().get_piece_a("d8").map(|p| p.as_fen()),
            Some('R')
        );
    }

    #[test]
    fn test_byrne_fischer_1956() {
        let input = load_pgn("byrne_fischer_1956.pgn");
        let game = play_pgn(&input);

        assert_eq!(game.moves_count(), 41);
        assert_eq!(game.game_result(), "0-1");
        assert_eq!(
            game.metadata().get("Event").map(String::as_str),
            Some("Third Rosenwald Trophy")
        );
        assert_eq!(
            game.metadata().get("Black").map(String::as_str),
            Some("Robert James Fischer")
        );
        assert_eq!(
            game.as_fen(),
            "1Q6/5pk1/2p3p1/1p2N2p/1b5P/1bn5/2r3P1/2K5 w - - 16 41"
        );
    }

    #[test]
    fn test_fischer_spassky() {
        let input = load_pgn("fischer-spassky.pgn");
        let game = play_pgn(&input);

        assert_eq!(game.moves_count(), 43);
        assert_eq!(game.game_result(), "1/2-1/2");
        assert_eq!(
            game.metadata().get("Event").map(String::as_str),
            Some("F/S Return Match")
        );
        assert_eq!(
            game.as_fen(),
            "8/8/4R1p1/2k3p1/1p4P1/1P1b1P2/3K1n2/8 b - - 2 42"
        );
        assert_eq!(game.board().active_color, Color::Black);
    }

    #[test]
    fn test_shenzlong24() {
        let input = load_pgn("shenzlong24.pgn");
        let game = play_pgn(&input);

        assert_eq!(game.moves_count(), 64);
        assert_eq!(game.game_result(), "1-0");
        assert_eq!(
            game.metadata().get("Event").map(String::as_str),
            Some("5th Shenzhen Longgang")
        );
        assert_eq!(
            game.metadata().get("White").map(String::as_str),
            Some("Erigaisi, Arjun")
        );
        assert_eq!(game.as_fen(), "3k4/6P1/p7/3p2P1/4qQK1/8/8/8 b - - 6 63");
    }

    #[test]
    fn test_malformed_pgn_files_are_rejected() {
        // `anastasian-lewis.pgn` contains an invalid token ("Z0").
        assert!(PGNGame::new(&load_pgn("anastasian-lewis.pgn")).is_none());
        // `andersen_kieseritzky_1851.pgn` is missing the opening `[` of its first tag.
        assert!(PGNGame::new(&load_pgn("andersen_kieseritzky_1851.pgn")).is_none());
    }

    #[test]
    fn test_malformed_pgn_string_is_rejected() {
        assert!(PGNGame::new("this is not a PGN game").is_none());
        assert!(PGNGame::new("").is_none());
    }

    #[test]
    fn test_invalid_move_reports_error() {
        let mut game =
            PGNGame::new("1. e4 e5 2. Qh5 Qe7 3. Qxe5 Qxe5 4. Qh5 1-0").expect("PGN should parse");
        assert_eq!(game.moves_count(), 4);
        assert_eq!(game.play_silently(), Err(ChessMoveError::StartPieceMissing));
    }

    #[test]
    fn test_pgn_pawn_promotion() {
        let mut game = PGNGame::new("1. e4 d5 2. exd5 c6 3. dxc6 Nf6 4. cxb7 e5 5. bxa8=Q 1-0")
            .expect("PGN should parse");
        assert_eq!(game.moves_count(), 5);
        assert!(game.play_silently().is_ok());
        let promoted = game.board().get_piece_a("a8").expect("queen on a8");
        assert_eq!(promoted.color, Color::White);
        assert_eq!(promoted.piece_type, PieceType::Queen);
    }
}
