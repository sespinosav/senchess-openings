"""Aggregate a fixed CC0 archive prefix. No player or game IDs are retained."""

import itertools, io, struct, re, hashlib, json, sys
from pathlib import Path
from collections import Counter
import chess, zstandard
from common import DATA, key

SPEEDS = ["Bullet", "Blitz", "Rapid", "Classical"]
SAMPLE = "8db0d441f746699fcbbb0f6f130328e0ecbf103822bc43ed1f24d28230869c48"


def observations(source):
    counts = Counter()
    for text in source:
        if text.startswith("[Event "):
            h = {}
        if text.startswith("["):
            k, _, v = text.partition(' "')
            if k[1:] in (
                "WhiteElo",
                "BlackElo",
                "Event",
                "FEN",
                "WhiteTitle",
                "BlackTitle",
                "Result",
            ):
                h[k[1:]] = v.rstrip().rstrip('"]')
        if (
            not text.startswith("1. ")
            or not text.endswith("\n")
            or "FEN" in h
            or "BOT" in h.values()
        ):
            continue
        name = h.get("Event", "").split()
        if len(name) < 2 or name[0] != "Rated" or name[1] not in SPEEDS:
            continue
        cleaned = re.sub(r"\{[^}]*\}|\d+\.+", " ", text)
        if "(" in cleaned:
            continue
        try:
            outcome = ["1-0", "1/2-1/2", "0-1"].index(h["Result"])
            bands = [
                min(7, max(0, (int(h[c + "Elo"]) - 1000) // 200))
                for c in ("White", "Black")
            ]
            moves = cleaned.split()
            if len(moves) < 2 or moves[-1] != h["Result"]:
                continue
            b = chess.Board()
            records = []
            for ply, word in enumerate(moves[:-1][:24]):
                k = key(b)
                m = b.push_san(word)
                if not m:
                    raise ValueError("Null move")
                records.append(
                    k
                    + struct.pack(
                        "<5sBBB",
                        m.uci().encode(),
                        SPEEDS.index(name[1]),
                        bands[ply % 2],
                        outcome,
                    )
                )
        except (KeyError, ValueError):
            continue
        counts[name[1]] += 1
        yield from records
    print(dict(counts), flush=True)
    (DATA / "sample.json").write_text(
        json.dumps(dict(counts), indent=2, sort_keys=True) + "\n"
    )


if __name__ == "__main__":
    raw = Path(sys.argv[1]).read_bytes()
    assert hashlib.sha256(raw).hexdigest() == SAMPLE
    with io.TextIOWrapper(
        zstandard.ZstdDecompressor().stream_reader(io.BytesIO(raw)), encoding="utf8"
    ) as source:
        rows = sorted(observations(source))
    offset = positions = 0
    with (DATA / "statistics.idx").open("wb") as idx, (DATA / "statistics.bin").open(
        "wb"
    ) as data:
        for k, group in itertools.groupby(rows, lambda x: x[:34]):
            start = offset
            for segment, items in itertools.groupby(group, lambda x: x[34:-1]):
                wdl = [0, 0, 0]
                for item in items:
                    wdl[item[-1]] += 1
                data.write(segment + struct.pack("<xIII", *wdl))
                offset += 1
            idx.write(k + struct.pack("<HI", offset - start, start))
            positions += 1
    print("positions, segments, observations", positions, offset, len(rows))
