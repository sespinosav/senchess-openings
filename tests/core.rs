use senchess_openings::PositionKey;

const LOPEZ: &str = "r1bqkbnr/pppp1ppp/2n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R b KQkq -";

#[test]
fn packed_key_round_trip() {
    let k = PositionKey::from_epd(LOPEZ).unwrap();
    assert_eq!(k.as_bytes()[0], 0x24);
    assert_eq!(k.as_bytes()[32..], [31, 0]);
    assert_eq!(PositionKey::from_bytes(*k.as_bytes()), k);
    let ep = PositionKey::from_epd("6k1/8/8/3pP3/8/8/8/4K3 w - d6").unwrap();
    assert_eq!(ep.as_bytes()[33], 44);
}

#[test]
fn malformed_keys_are_errors() {
    for input in [
        "",
        "8/8/8/8/8/8/8/8/8 w - -",
        "8/8/8/8/8/8/8/7 w - -",
        "8/8/8/8/8/8/8/71 w - -",
        "8/8/8/8/8/8/8/7µ w - -",
        "8/8/8/8/8/8/8/8Q w - -",
        "8/8/8/8/8/8/8/8 b KK -",
        "8/8/8/8/8/8/8/8 x - -",
        "8/8/8/8/8/8/8/8 w - a3",
        "8/8/8/8/8/8/8/8 b - i3",
        "8/8/8/8/8/8/8/8 b - - 0 1",
    ] {
        assert!(PositionKey::from_epd(input).is_err(), "{input}");
    }
}

#[cfg(feature = "catalog")]
#[test]
fn catalog_by_position() {
    let key = PositionKey::from_epd(LOPEZ).unwrap();
    assert!(key.openings().any(|l| l.eco() == "C60"));
    let route = senchess_openings::catalog::line("sl-b25c8eec949009fb").unwrap();
    assert_eq!(route.continuations(&key).next(), Some((5, "a7a6")));
    assert_eq!(PositionKey::from_bytes([255; 34]).routes().count(), 0);
}

#[cfg(feature = "theory")]
#[test]
fn theory_by_position() {
    assert_eq!(PositionKey::from_epd(LOPEZ).unwrap().theory().len(), 3);
}

#[cfg(feature = "statistics")]
#[test]
fn statistics_by_position() {
    use senchess_openings::statistics::Speed;
    let key = PositionKey::from_epd(LOPEZ).unwrap();
    let (row, p) = key
        .frequencies(Speed::Blitz, 1900)
        .find(|(r, _)| r.uci == "a7a6")
        .unwrap();
    assert_eq!(row.games(), 37);
    assert!((p - 37.0 / 116.0).abs() < 1e-9);
}

#[cfg(feature = "rules")]
#[test]
fn adapter_matches_direct_keys() {
    use senchess_openings::Board;
    let b = Board::from_moves("e2e4 e7e5 g1f3 b8c6 f1b5").unwrap();
    assert_eq!(*b, PositionKey::from_epd(LOPEZ).unwrap());
    for (fen, epd) in [
        (
            "4r1k1/8/8/3pP3/8/8/8/4K3 w - d6 0 2",
            "4r1k1/8/8/3pP3/8/8/8/4K3 w - -",
        ),
        (
            "6k1/8/8/3pP3/8/8/8/4K3 w - d6 0 2",
            "6k1/8/8/3pP3/8/8/8/4K3 w - d6",
        ),
        (
            "6k1/8/8/8/3Pp3/8/8/4K3 b - d3 0 2",
            "6k1/8/8/8/3Pp3/8/8/4K3 b - d3",
        ),
    ] {
        assert_eq!(
            Board::from_fen(fen).unwrap().key(),
            *PositionKey::from_epd(epd).unwrap().as_bytes()
        );
    }
}
