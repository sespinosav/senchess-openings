"""Shared offline encodings. All positions originate in legal standard play."""

import csv, hashlib, struct
from pathlib import Path
import chess

DATA = Path(__file__).resolve().parents[1] / "data"


def key(b):
    packed = bytearray(34)
    for square, piece in b.piece_map().items():
        packed[square // 2] |= (" PNBRQKpnbrqk".index(piece.symbol())) << (
            4 * (square % 2)
        )
    packed[32] = int(not b.turn) * 16 + sum(
        1 << i for i, c in enumerate("KQkq") if c in b.castling_xfen()
    )
    if b.has_legal_en_passant():
        packed[33] = b.ep_square + 1
    return bytes(packed)


def index(name, groups, record):
    """Sorted exact keys followed by a separate fixed-width row array."""
    keys, rows = bytearray(), bytearray()
    offset = 0
    for k in sorted(groups):
        values = groups[k]
        keys.extend(k + struct.pack("<HI", len(values), offset))
        for v in values:
            rows.extend(record(v))
        offset += len(values)
    (DATA / (name + ".idx")).write_bytes(keys)
    (DATA / (name + ".bin")).write_bytes(rows)
    print(name, len(groups), offset, len(keys) + len(rows), flush=True)


def routes(folder):
    lines = {}
    for letter in "abcde":
        with (folder / (letter + ".tsv")).open(encoding="utf8") as f:
            for row in csv.DictReader(f, delimiter="\t"):
                board = chess.Board()
                positions = [key(board)]
                for word in row["pgn"].split():
                    if not word.endswith("."):
                        board.push_san(word)
                        positions.append(key(board))
                moves = " ".join(m.uci() for m in board.move_stack)
                label = "sl-" + hashlib.sha256(moves.encode()).hexdigest()[:16]
                assert label not in lines
                lines[label] = (row["eco"], row["name"], moves, positions)
    assert len(lines) == 3865
    return lines
