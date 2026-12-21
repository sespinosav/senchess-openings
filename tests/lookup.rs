#![cfg(feature = "rules")]

use senchess_openings::Board;

#[test]
fn keys_obey_castling_counters_and_en_passant() {
    assert!(Board::from_fen("bogus").is_err());
    let key = |s: &str| Board::from_fen(s).unwrap().key();
    assert_eq!(
        key("4r1k1/8/8/3pP3/8/8/8/4K3 w - d6 0 2"),
        key("4r1k1/8/8/3pP3/8/8/8/4K3 w - - 8 3")
    );
    assert_ne!(
        key("6k1/8/8/3pP3/8/8/8/4K3 w - d6 0 2"),
        key("6k1/8/8/3pP3/8/8/8/4K3 w - - 0 2")
    );
    assert_ne!(
        key("6k1/8/8/8/8/8/8/4K2R w K - 0 2"),
        key("6k1/8/8/8/8/8/8/4K2R w - - 0 2")
    );
}
#[cfg(feature = "catalog")]
#[test]
fn morphy() {
    let b = Board::from_moves("e2e4 e7e5 g1f3 b8c6 f1b5").unwrap();
    let line = senchess_openings::catalog::line("sl-b25c8eec949009fb").unwrap();
    assert_eq!(line.eco(), "C70");
    assert_eq!(
        line.continuations(&b).collect::<Vec<_>>(),
        vec![(5, "a7a6")]
    );
    assert!(
        b.play("a7a6")
            .unwrap()
            .openings()
            .any(|l| l.id() == line.id())
    );
}
#[cfg(feature = "theory")]
#[test]
fn root_analysis() {
    let v: Vec<_> = Board::default().theory().collect();
    assert_eq!(v.len(), 3);
    for line in v {
        assert!(Board::from_moves(line.pv).is_ok());
    }
}
#[cfg(feature = "statistics")]
#[test]
fn root_frequencies() {
    let s: Vec<_> = Board::default().statistics().collect();
    assert!(s.iter().any(|x| x.uci == "e2e4"));
    assert!(s.iter().map(|x| x.games()).sum::<u64>() > 20000);
}

#[test]
fn reject_impossible_moves() {
    assert!(Board::from_moves("e2e5").is_err());
    assert!(Board::default().play("e2e4q").is_err());
    assert!(Board::from_moves("e2e4 e7e5").unwrap().play("é").is_err());
    assert_eq!(
        Board::from_moves("d2d4 g7g6 g1f3").unwrap().key(),
        Board::from_moves("g1f3 g7g6 d2d4").unwrap().key()
    );
}

#[cfg(feature = "catalog")]
#[test]
fn replay_all_routes() {
    use senchess_openings::catalog::*;
    assert_eq!(lines().len(), 3865);
    assert_eq!(prefix("").count(), LINE_COUNT);
    assert!(prefix("e2e").next().is_none());
    assert!(line("unknown").is_none());
    let mut endpoints = std::collections::HashSet::new();
    for route in lines() {
        assert_eq!(line(route.id()), Some(route));
        assert!(prefix(route.moves()).any(|l| l == route));
        let b = Board::from_moves(route.moves()).unwrap();
        assert!(b.openings().any(|l| l == route));
        endpoints.insert(b.key());
    }
    assert!(endpoints.len() <= LINE_COUNT);
    let a = Board::from_moves("d2d4 g7g6 g1f3").unwrap();
    let b = Board::from_moves("g1f3 g7g6 d2d4").unwrap();
    let ids = |p: Board| p.routes().map(|o| o.line.id()).collect::<Vec<_>>();
    assert!(!ids(a).is_empty());
    assert_eq!(ids(a), ids(b));
}

#[cfg(all(feature = "catalog", feature = "theory"))]
#[test]
fn replay_all_principal_variations() {
    let mut seen = std::collections::HashSet::new();
    let mut count = 0;
    for route in senchess_openings::catalog::lines() {
        let mut b = Board::default();
        for m in std::iter::once("").chain(route.moves().split_whitespace()) {
            if !m.is_empty() {
                b = b.play(m).unwrap();
            }
            if seen.insert(b.key()) {
                for var in b.theory() {
                    let mut successor = b;
                    for uci in var.pv.split_whitespace() {
                        successor = successor.play(uci).unwrap();
                    }
                    assert!(var.depth > 0 && var.nodes > 0);
                    count += 1;
                }
            }
        }
    }
    assert_eq!((seen.len(), count), (7983, 23906));
}

#[cfg(feature = "statistics")]
#[test]
fn frequencies_have_explicit_denominators() {
    use senchess_openings::statistics::{Band, Speed};
    let b = Board::default();
    for rating in [0, 1199, 1200, 1399, 1400, 1999, 2000, 2399, 2400, 65535] {
        assert!(Band::for_rating(rating).range().contains(&rating));
        for speed in [Speed::Bullet, Speed::Blitz, Speed::Rapid, Speed::Classical] {
            let mut prob = 0.;
            for (r, p) in b.frequencies(speed, rating) {
                assert_eq!(r.speed, speed);
                assert!(r.band.range().contains(&rating));
                assert!(b.play(r.uci).is_ok());
                prob += p;
            }
            assert!(prob == 0. || (prob - 1.).abs() < 1e-10);
        }
    }
    let end = Board::from_fen("6k1/8/8/8/8/8/8/4K3 w - - 0 1").unwrap();
    assert_eq!(end.frequencies(Speed::Blitz, 1600).count(), 0);
}
