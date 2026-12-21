# Senchess Openings

**Look up a chess position locally in Rust.** Identify named openings across move orders, inspect Stockfish lines and explore what players actually chose by rating and speed. No service, runtime model download or engine process is required.

[![Rust and data](https://github.com/sespinosav/senchess-openings/actions/workflows/rust.yml/badge.svg)](https://github.com/sespinosav/senchess-openings/actions/workflows/rust.yml) · [Data and limitations](DATA.md) · [MIT license](LICENSE)

![One position connects three independent opening indexes](docs/overview.svg)

## Try it

The default reader needs **zero external crates**. It includes all three data layers. With the position after **1.e4 e5 2.Nf3 Nc6 3.Bb5**, the catalog identifies the Ruy Lopez (C60). In the 1800–1999 blitz sample, 37 of 116 replies were `a7a6` (31.90%). Following it reaches the Morphy Defense (C70).

### Install from Git

```toml
[dependencies]
senchess-openings = { git = "https://github.com/sespinosav/senchess-openings", tag = "v0.2.0" }
```

The default features are `catalog`, `theory` and `statistics`. For a smaller executable add `default-features = false, features = ["catalog"]` inside the dependency table. The repository checkout contains all data regardless of feature selection.

```rust
use senchess_openings::{PositionKey, catalog, statistics::Speed};

fn main() -> Result<(), senchess_openings::InvalidKey> {
    let key = PositionKey::from_epd(
        "r1bqkbnr/pppp1ppp/2n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R b KQkq -"
    )?;
    let route = catalog::line("sl-b25c8eec949009fb").unwrap();
    assert_eq!(route.continuations(&key).next(), Some((5, "a7a6")));

    for name in key.openings() {
        println!("{} {}", name.eco(), name.name());
    }
    for v in key.theory() {
        println!("{:?} {:?} {}", v.bound, v.score, v.pv);
    }
    for (row, p) in key.frequencies(Speed::Blitz, 1900) {
        println!("{} {:.2}% (n={})", row.uci, p * 100.0, row.games());
    }
    Ok(())
}
```

### Optional move validation and migration from 0.1

If you already use `Board` or `Error`, enable `rules` when upgrading to 0.2. Existing board method calls continue to work through the cached `PositionKey`. The data release stays at `0.1.0`.

```toml
[dependencies]
senchess-openings = { git = "https://github.com/sespinosav/senchess-openings", tag = "v0.2.0", features = ["rules"] }
```

```rust
use senchess_openings::Board;

fn main() -> Result<(), senchess_openings::Error> {
    let board = Board::from_moves("e2e4 e7e5 g1f3 b8c6 f1b5")?;
    assert!(board.play("a7a6")?.openings().any(|line| line.eco() == "C70"));
    Ok(())
}
```

From a clone, run `cargo run --locked --release --features rules --example explore -- e2e4 e7e5 g1f3 b8c6 f1b5`.

## Choose a layer

| Feature | Included evidence | Embedded bytes |
| --- | --- | ---: |
| `catalog` | 3,865 named routes, 500 ECO codes, 7,983 positions | 934,625 |
| `theory` | 23,906 principal variations across 7,981 nonterminal positions | 1,657,976 |
| `statistics` | 2,186,822 observations across 1,299,272 positions | 84,917,380 |
| **All** | **Local immutable data** | **87,509,981** |

The total is 83.46 MiB of indexed data. Process memory and binary size also depend on the application, target and pages accessed.

- **Position key.** `PositionKey::from_epd` checks the syntax of exactly four fields. Supply a validated position with castling rights in KQkq order, omitting unavailable rights. Use `-` for no rights or no legal en passant capture. A raw FEN target can be misleading when a pawn is pinned. `PositionKey::from_bytes` accepts the [packed format](DATA.md) verbatim. A missing key yields empty results.
- **Optional rules.** `Board::from_fen` accepts a six-field standard FEN. `Board::from_moves` starts from the initial position. `play` returns a new board. Invalid input is an error. A valid board outside an index returns an empty iterator.
- **Name and route.** Use `openings()` for names ending here, `routes()` for all compatible routes and offsets, and `catalog::prefix` for a specific move order. A line ID identifies one UCI path. ECO codes and display names can repeat. Endpoints have no next move.
- **Analysis.** `theory()` exposes up to three engine candidates and the first eight plies of each continuation. Positive scores favor the side to move. Check mate and score bounds explicitly. This is a finite search snapshot, with no editorial verdict on which moves are established theory.
- **Observed play.** `statistics()` returns raw White wins, draws and Black wins per move and segment. `frequencies` normalizes within the chosen speed and mover rating band. Missing data stays missing. Counts represent move occurrences, so a repeated position can contribute twice.

## How it works

For consumers that need move validation, the `rules` feature adds a local adapter. Cargo fetches the [Senchess Rules source](https://github.com/sespinosav/senchess-rules-engine/tree/v1.0.1) at build time. The local [Senchess Rules library](https://github.com/sespinosav/senchess-rules-engine) validates standard positions and legal UCI moves with gateway features disabled. A 34-byte key captures placement, side, castling rights and only legally capturable en passant. Move counters stay in the optional board. Transpositions resolve to the same key.

Each feature embeds a sorted directory and compact rows. The reader uses safe Rust, binary search and borrowed slices. An indexed lookup costs O(log N + k) to visit k matches, with bounded route lengths. The directory is ready when the program starts. There is no graph reconstruction or external database. The three independent directories share one encoding so unused layers can be compiled out.

## Verify and measure

```sh
sh tools/check_consumer.sh
cargo test --locked --release
cargo test --locked --release --all-features
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo doc --all-features --locked --no-deps --open
python3 tools/check_data.py
cargo run --locked --release --features rules --example measure
```

The microbenchmark rotates five pre-parsed boards and reads the first item in each index over eleven batches of 100,000 calls. Its median describes warm lookup only. Measure full replay, cold startup and all returned rows separately for your application.

The offline smoke test starts a separate consumer with an empty Cargo home and a local copy of this library. Running Cargo in the library repository itself can require fetching optional dependencies to resolve the root manifest, even with `rules` disabled.

The test suite replays every catalog endpoint and published principal variation. Continuous integration exercises all sixteen feature combinations. See [DATA.md](DATA.md) for the source revisions, rating bands, limitations and rebuild instructions.

## Contributing

Use English and Conventional Commits. Include a reproduction position and expected behavior for any lookup issue. For new data, document provenance, rights, selection filters and validation. Keep raw archives and player identifiers out of the repository.

Code is [MIT](LICENSE). Bundled opening data is [CC0](data/CC0.txt). Upstream tools retain their respective licenses.
