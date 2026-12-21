# Data release 0.1.0

The public data in this release is dedicated under [CC0 1.0](data/CC0.txt). The code is distributed under [MIT](LICENSE). There are no game records, account identifiers, engine binaries or network weights in the data files.

## Catalog

[lichess-org/chess-openings](https://github.com/lichess-org/chess-openings/tree/48a8c0e733facfdc9a3723fe882e51ec28014074), CC0. The five tables contain ECO, English name and PGN. Replay from the initial position with python-chess. Use the first 16 lowercase hex digits of SHA-256 of the space-separated UCI sequence, prefixed with `sl-`, as a route label. Reject collisions during generation. Use both version and label when persisting references.

3,865 routes have 3,177 distinct names. The position index retains 41,565 occurrences including start nodes and endpoints. Paths can transpose or repeat a position. Reaching the same board does not prove knowledge of a particular route.

## Theory

Offline [Stockfish 19](https://github.com/official-stockfish/Stockfish/releases/tag/sf_19), standard chess, fresh search per position, one thread per engine, 16 MiB hash, depth 11 and MultiPV 3. The generator processes up to three independent chunks concurrently. Each root uses canonical EPD and counters 0 and 1, without repetition history. Of 7,983 positions, two are terminal. Up to eight plies per variation are stored. The reported depth and node count belong to the original result. A score is from the root mover's perspective. Bounds and mate distances have separate representations.

This is reproducible analysis evidence for comparing candidates. It does not certify book soundness or include an annotated masters database. Some strong alternatives fall outside MultiPV. Do not treat an absent move as a losing one. Different CPU builds and search versions can produce different results. The reference macOS binary SHA-256 was `8eed61129d1493c5d1f2fd9323f0c54c47ac49319911fbde18c6b9c87e8b13c5`.

## Statistics

[June 2025 Lichess standard rated archive](https://database.lichess.org/#standard_games), CC0. First 33,554,432 compressed bytes, SHA-256 `8db0d441f746699fcbbb0f6f130328e0ecbf103822bc43ed1f24d28230869c48`. Include complete standard-start records with numeric ratings and a result matching the movetext. Exclude marked bots, custom FENs, variations and unparseable opening sequences. Count up to 24 plies per game, retaining earlier observations from short games. No attempt to infer whether a player remembered a move.

| Speed | Games |
| --- | ---: |
| Bullet | 36,696 |
| Blitz | 44,218 |
| Rapid | 11,770 |
| Classical | 349 |
| **Total** | **93,033** |

The eight mover-rating bins are below 1200, 1200–1399, 1400–1599, 1600–1799, 1800–1999, 2000–2199, 2200–2399 and 2400+. These are Lichess ratings. Within a position, speed and bin, the frequency of a move is its occurrence count divided by the sum across all observed moves in that cohort. Win counts always use White's perspective. The sample is sequential, clustered and sparse. **1,557,777 of 1,647,325 move/position/cohort cells contain one observation.** Avoid drawing conclusions from small denominators, especially for rare openings and classical play. Missing cells do not imply zero probability.

## Storage

Each directory uses lexicographically sorted 40-byte rows. Each contains a 34-byte position key, a little-endian u16 count and a little-endian u32 record offset. Squares start at a1. Even indices occupy the low nibble and odd indices the high nibble. Use zero for empty, then PNBRQKpnbrqk numbered 1–12. Byte 32 uses bits 0–3 for KQkq and bit 4 for Black. Byte 33 is a legal en passant target plus one, otherwise zero.

- Catalog records contain a u16 line ordinal and u8 offset. The line directory stores a u32 string offset and u16 byte count. The separate UCI ordering stores u16 ordinals.
- Theory records use 56 bytes for flags, depth, signed score, nodes and a 48-byte UCI continuation.
- Statistics records use 20 bytes for UCI, speed, rating band, padding and three u32 result counters.

## Rebuild outside the application

Use Python 3.12 in a virtual environment. Supply an independently obtained Stockfish 19 executable via `STOCKFISH`. Run from the repository root.

```sh
python -m pip install -r tools/requirements.txt
lab=$(mktemp -d)
git clone https://github.com/lichess-org/chess-openings "$lab/book"
git -C "$lab/book" checkout --detach 48a8c0e733facfdc9a3723fe882e51ec28014074
curl -fL --range 0-33554431 --max-filesize 33554432 -o "$lab/games.zst" https://database.lichess.org/standard/lichess_db_standard_rated_2025-06.pgn.zst
python tools/catalog.py "$lab/book"
python tools/theory.py "$lab/book" "$STOCKFISH"
python tools/statistics.py "$lab/games.zst"
python tools/check_data.py
cargo test --release --locked
sha256sum -c SHA256SUMS
```

Use `shasum -a 256 -c SHA256SUMS` on macOS. Checksums identify the shipped snapshot. Review any differences before using a new build. Only publish updated evidence with fresh provenance, tests and a new version.
