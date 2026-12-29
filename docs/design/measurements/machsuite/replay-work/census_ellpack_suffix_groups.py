"""Count candidate terminal prefix extents on the frozen optimization inputs."""
from collections import Counter
from pathlib import Path
from math import isfinite
from struct import pack
import sys

from recover_workers import digest, read, write

stem, comparator = sys.argv[1:3]
published = read(Path(stem + "-proof/results.json"))
data = {}
for size in ("small", "stock", "large"):
    case = "ellpack/" + size
    supplied = Path("cases", case, "typed-inputs.json")
    fixture = read(supplied)
    weights = fixture["weights"]["values"]
    keys = fixture["columns"]["values"]
    values = fixture["vector"]["values"]
    proof = published[case]["baseline"]
    n = proof["proof"]["rows"]
    width = proof["proof"]["fixed_width"]
    assert width >= 2
    assert len(weights) == len(keys) == width * n and isfinite(values[0])
    assert all(0 <= key < len(values) for key in keys)
    words = [(key, pack("<d", weight)) for key, weight in zip(keys, weights, strict=True)]
    extents = []
    for start in range(0, len(words), width):
        section = words[start:start + width]
        last = max((i for i, word in enumerate(section, 1) if word != (0, bytes(8))), default=0)
        extents.append(max(2, min(width, (last + 1) // 2 * 2)))
    paired = [2 * max(a,b) for a,b in zip(extents[::2], extents[1::2])]
    if n % 2:
        paired.append(extents[-1])
    old = proof["full"]["value_loads"] if "full" in proof else proof["rows"]["gathers"]
    counts = dict(row_local=sum(extents), adjacent_pair=sum(paired), published=old)
    assert sum(extents) < old and all(map(isfinite, weights + values))
    object = Path(comparator + "-qualified", case, "original", "entry.o")
    assert digest(object) == proof["sha"]
    data[case] = dict(input_sha256=digest(supplied), object_sha256=proof["sha"], counts=counts,
                      rounded_prefix_counts=dict(sorted(Counter(extents).items())))
    print(case, counts, flush=True)
write(Path(stem + "-suffix-census.json"), data)
