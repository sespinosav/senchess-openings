"""Offline Stockfish reference. Only the resulting numerical facts are packaged."""

import concurrent.futures, sys, struct
from pathlib import Path
import chess, chess.engine
from common import routes, index


def evaluate(chunk):
    binary, boards = chunk
    results = {}
    with chess.engine.SimpleEngine.popen_uci(str(binary)) as sf:
        assert sf.id["name"].startswith("Stockfish 19")
        sf.configure({"Threads": 1, "Hash": 16})
        for k, epd in boards:
            b = chess.Board(epd + " 0 1")
            if b.is_game_over():
                continue
            infos = sf.analyse(
                b, chess.engine.Limit(depth=11), multipv=3, game=object()
            )
            results[k] = []
            for info in infos:
                score = info["score"].pov(b.turn)
                pv = info["pv"][:8]
                check = b.copy()
                for m in pv:
                    assert check.is_legal(m)
                    check.push(m)
                assert pv
                flags = (
                    int(score.is_mate())
                    + 2 * int(info.get("lowerbound", False))
                    + 4 * int(info.get("upperbound", False))
                )
                results[k].append(
                    (
                        flags,
                        info["depth"],
                        score.mate() if score.is_mate() else score.score(),
                        info["nodes"],
                        " ".join(m.uci() for m in pv).encode(),
                    )
                )
    return results


if __name__ == "__main__":
    src, engine = map(Path, sys.argv[1:])
    boards = {}
    for _, _, moves, keys in routes(src).values():
        b = chess.Board()
        for i, k in enumerate(keys):
            boards.setdefault(k, b.epd())
            if i < len(keys) - 1:
                b.push_uci(moves.split()[i])
    assert len(boards) == 7983
    items = sorted(boards.items())
    groups = {}
    with concurrent.futures.ProcessPoolExecutor(max_workers=3) as pool:
        for n, res in enumerate(
            pool.map(
                evaluate,
                [
                    (engine.resolve(), items[i : i + 256])
                    for i in range(0, len(items), 256)
                ],
            )
        ):
            groups.update(res)
            print(n, len(groups), flush=True)
    index("theory", groups, lambda r: struct.pack("<BBhI48s", *r))
