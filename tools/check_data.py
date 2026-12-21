"""Verify embedded directory structure, coverage, and totals without dependencies."""

import json
from pathlib import Path
from struct import iter_unpack
from collections import Counter

ROOT = Path(__file__).resolve().parents[1] / "data"
totals = Counter()
singletons = 0
for layer, width, nodes, records in [
    ("catalog", 3, 7983, 41565),
    ("theory", 56, 7981, 23906),
    ("statistics", 20, 1299272, 1647325),
]:
    directory = (ROOT / (layer + ".idx")).read_bytes()
    values = (ROOT / (layer + ".bin")).read_bytes()
    assert len(directory) == 40 * nodes and len(values) == width * records
    previous = b""
    offset = 0
    for k, count, start in iter_unpack("<34sHI", directory):
        assert (
            k > previous and count and start == offset and k[32] <= 31 and k[33] <= 64
        )
        previous = k
        offset += count
        if layer == "theory":
            assert count <= 3
    assert offset == records
    if layer == "statistics":
        for move, speed, band, w, d, b in iter_unpack("<5sBBxIII", values):
            assert (
                speed <= 3
                and band <= 7
                and w + d + b
                and len(move.rstrip(b"\0")) in (4, 5)
            )
            totals[speed] += w + d + b
            singletons += w + d + b == 1
        assert sum(totals.values()) == 2186822
        print("Cells with a single observation:", singletons)
    if layer == "theory":
        for flags, depth, score, n, pv in iter_unpack("<BBhI48s", values):
            assert flags in (0, 1) and depth == 11 and n and pv.strip(b"\0")
    print(layer, nodes, records)
assert sum(json.loads((ROOT / "sample.json").read_text()).values()) == 93033
