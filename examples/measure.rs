//! Local, warmed lookup microbenchmark on pre-parsed positions.
use senchess_openings::Board;
use std::{hint::black_box, time::Instant};
fn main() {
    let boards: Vec<_> = [
        "",
        "e2e4",
        "e2e4 e7e5 g1f3 b8c6 f1b5",
        "d2d4 g8f6 c2c4",
        "e2e4 c7c5 g1f3",
    ]
    .map(|m| Board::from_moves(m).unwrap())
    .into();
    let run = |label: &str, f: fn(&Board) -> usize| {
        let mut times = [0u128; 11];
        let n = 100_000;
        for t in &mut times {
            let start = Instant::now();
            for i in 0..n {
                black_box(f(black_box(&boards[i % boards.len()])));
            }
            *t = start.elapsed().as_nanos() / n as u128;
        }
        times.sort();
        println!("{label}: {} ns per lookup (median, warm)", times[5]);
    };
    run("Catalog", |b| b.routes().next().map_or(0, |r| r.ply + 1));
    run("Theory", |b| {
        b.theory().next().map_or(0, |v| v.depth as usize)
    });
    run("Statistics", |b| {
        b.statistics().next().map_or(0, |r| r.games() as usize)
    });
}
