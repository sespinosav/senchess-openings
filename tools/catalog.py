"""Compile line identifiers, move-order index and all transposition offsets."""

import sys, struct, collections
from pathlib import Path
from common import routes, index, DATA

lines = routes(Path(sys.argv[1]))
groups = collections.defaultdict(list)
strings = bytearray()
order = []
with (DATA / "lines.bin").open("wb") as directory:
    for i, (code, (eco, name, moves, keys)) in enumerate(sorted(lines.items())):
        order.append((moves, i))
        payload = f"{code}\t{eco}\t{name}\t{moves}".encode()
        directory.write(struct.pack("<IH", len(strings), len(payload)))
        strings.extend(payload)
        for ply, k in enumerate(keys):
            groups[k].append((i, ply))
(DATA / "names.txt").write_bytes(strings)
(DATA / "order.bin").write_bytes(
    b"".join(struct.pack("<H", i) for _, i in sorted(order))
)
index("catalog", groups, lambda v: struct.pack("<HB", *v))
