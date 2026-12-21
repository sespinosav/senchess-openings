use senchess_openings::Board;
fn main() -> Result<(), senchess_openings::Error> {
    let path = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    let b = Board::from_moves(&path)?;
    println!("{}", b.fen());
    #[cfg(feature = "catalog")]
    for l in b.openings() {
        println!("{} {} {}", l.eco(), l.id(), l.name());
    }
    #[cfg(feature = "theory")]
    for v in b.theory() {
        println!("{:?} {:?} at depth {}  {}", v.bound, v.score, v.depth, v.pv);
    }
    #[cfg(feature = "statistics")]
    for (row, p) in b.frequencies(senchess_openings::statistics::Speed::Blitz, 1900) {
        println!(
            "Blitz 1800–1999  {}  {:.2}%  n={}",
            row.uci,
            100. * p,
            row.games()
        );
    }
    Ok(())
}
