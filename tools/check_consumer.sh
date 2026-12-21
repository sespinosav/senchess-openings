#!/bin/sh
# Prove an external consumer can use all default indexes without a registry or Git cache.
set -eu
root=$(CDPATH='' cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/src"
cd "$tmp"
export CARGO_HOME="$tmp/cargo"
cat >Cargo.toml <<EOF
[package]
name = "offline-reader"
version = "0.0.0"
edition = "2024"
[dependencies]
senchess-openings = { path = "$root" }
EOF
cat >src/main.rs <<'RS'
use senchess_openings::PositionKey;

fn main() {
    let key = PositionKey::from_epd("r1bqkbnr/pppp1ppp/2n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R b KQkq -").unwrap();
    assert!(key.openings().any(|line| line.eco() == "C60"));
    assert!(key.theory().next().is_some());
    assert!(key.statistics().next().is_some());
}
RS
cargo run --offline --quiet
cargo tree --offline --locked --prefix none > tree.txt
cat tree.txt
test "$(wc -l <tree.txt)" -eq 2
