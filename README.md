# Senchess Openings

**Look up a chess position locally in Rust.** Identify named openings across move orders, inspect Stockfish lines and explore what players actually chose by rating and speed. No service, runtime model download or engine process is required.

[![Rust and data](https://github.com/sespinosav/senchess-openings/actions/workflows/rust.yml/badge.svg)](https://github.com/sespinosav/senchess-openings/actions/workflows/rust.yml) · [Data and limitations](DATA.md) · [MIT license](LICENSE)

![One position connects three independent opening indexes](docs/overview.svg)

## Try it

From a clone, explore the position after **1.e4 e5 2.Nf3 Nc6 3.Bb5**.

```sh
cargo run --locked --release --example explore -- e2e4 e7e5 g1f3 b8c6 f1b5
```

This position is the **Ruy Lopez, C60**. In this release, 37 of 116 recorded blitz replies in the 1800–1999 band were `a7a6` (31.90%). Following it reaches the **Morphy Defense, C70**. This is a small historical sample. Read the count before interpreting any percentage.

### Install from Git

```toml
[dependencies]
senchess-openings = { git = "https://github.com/sespinosav/senchess-openings", tag = "v0.1.0" }
```

All three features are enabled by default. For a smaller executable add `default-features = false, features = ["catalog"]` inside the dependency table. The repository checkout contains all data regardless of feature selection.

```rust
use senchess_openings::{Board, catalog, statistics::Speed};

fn main() -> Result<(), senchess_openings::Error> {
    let board = Board::from_moves("e2e4 e7e5 g1f3 b8c6 f1b5")?;
    let route = catalog::line("sl-b25c8eec949009fb").unwrap();
    assert_eq!(route.continuations(&board).next(), Some((5, "a7a6")));

    for name in board.openings() {
        println!("{} {}", name.eco(), name.name());
    }
    for v in board.theory() {
        println!("{:?} {:?} {}", v.bound, v.score, v.pv);
    }
    for (row, p) in board.frequencies(Speed::Blitz, 1900) {
        println!("{} {:.2}% (n={})", row.uci, p * 100.0, row.games());
    }
    Ok(())
}
```

## Choose a layer

| Feature | Included evidence | Embedded bytes |
| --- | --- | ---: |
| `catalog` | 3,865 named routes, 500 ECO codes, 7,983 positions | 934,625 |
| `theory` | 23,906 principal variations across 7,981 nonterminal positions | 1,657,976 |
| `statistics` | 2,186,822 observations across 1,299,272 positions | 84,917,380 |
| **All** | **Local immutable data** | **87,509,981** |

The total is 83.46 MiB of indexed data. Process memory and binary size also depend on the application, target and pages accessed.

- **Position.** `Board::from_fen` accepts a six-field standard FEN. `Board::from_moves` starts from the initial position. `play` returns a new board. Invalid input is an error. A valid board outside an index returns an empty iterator.
- **Name and route.** Use `openings()` for names ending here, `routes()` for all compatible routes and offsets, and `catalog::prefix` for a specific move order. A line ID identifies one UCI path. ECO codes and display names can repeat. Endpoints have no next move.
- **Analysis.** `theory()` exposes up to three engine candidates and the first eight plies of each continuation. Positive scores favor the side to move. Check mate and score bounds explicitly. This is a finite search snapshot, with no editorial verdict on which moves are established theory.
- **Observed play.** `statistics()` returns raw White wins, draws and Black wins per move and segment. `frequencies` normalizes within the chosen speed and mover rating band. Missing data stays missing. Counts represent move occurrences, so a repeated position can contribute twice.

## How it works

The local [Senchess Rules library](https://github.com/sespinosav/senchess-rules-engine) validates standard positions and legal UCI moves with gateway features disabled. A 34-byte key captures placement, side, castling rights and only legally capturable en passant. Move counters stay in the board. Transpositions resolve to the same key.

Each feature embeds a sorted directory and compact rows. The reader uses safe Rust, binary search and borrowed slices. An indexed lookup costs O(log N + k) to visit k matches, with bounded route lengths. The directory is ready when the program starts. There is no graph reconstruction or external database. The three independent directories share one encoding so unused layers can be compiled out.

## Verify and measure

```sh
cargo test --locked --release
cargo clippy --locked --all-targets -- -D warnings
cargo doc --locked --no-deps --open
python3 tools/check_data.py
cargo run --locked --release --example measure
```

The microbenchmark rotates five pre-parsed boards and reads the first item in each index over eleven batches of 100,000 calls. Its median describes warm lookup only. Measure full replay, cold startup and all returned rows separately for your application.

The test suite replays every catalog endpoint and published principal variation. Continuous integration exercises all eight feature combinations. See [DATA.md](DATA.md) for the source revisions, rating bands, limitations and rebuild instructions.

## Contributing

Use English and Conventional Commits. Include a reproduction position and expected behavior for any lookup issue. For new data, document provenance, rights, selection filters and validation. Keep raw archives and player identifiers out of the repository.

Code is [MIT](LICENSE). Bundled opening data is [CC0](data/CC0.txt). Upstream tools retain their respective licenses.
