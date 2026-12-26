use ajedrez::{File, Rank, Square, SquareError};

#[test]
fn index_round_trip() {
    for i in 0..64u8 {
        let sq = Square::from_index(i).unwrap();
        assert_eq!(sq.index(), i);
    }
    assert!(Square::from_index(64).is_err());
}

#[test]
fn file_rank_round_trip() {
    for f in File::ALL {
        for r in Rank::ALL {
            let sq = Square::from_file_rank(f, r);
            assert_eq!(sq.file(), f);
            assert_eq!(sq.rank(), r);
        }
    }
}

#[test]
fn algebraic_round_trip() {
    for i in 0..64u8 {
        let sq = Square::from_index(i).unwrap();
        let name = sq.to_algebraic();
        let parsed: Square = name.parse().unwrap();
        assert_eq!(parsed, sq);
    }
}

#[test]
fn invalid_names() {
    assert_eq!(
        "z1".parse::<Square>().unwrap_err(),
        SquareError::InvalidFile('z')
    );
    assert!("a0".parse::<Square>().is_err());
    assert!("a9".parse::<Square>().is_err());
    assert!("".parse::<Square>().is_err());
    assert!("a".parse::<Square>().is_err());
    assert!("a11".parse::<Square>().is_err());
}

#[test]
fn file_from_str() {
    assert_eq!("a".parse::<File>().unwrap(), File::A);
    assert!("z".parse::<File>().is_err());
}

#[test]
fn rank_from_number() {
    assert_eq!(Rank::from_number(1).unwrap(), Rank::R1);
    assert_eq!(Rank::from_number(8).unwrap(), Rank::R8);
    assert!(Rank::from_number(0).is_err());
    assert!(Rank::from_number(9).is_err());
}
