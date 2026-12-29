"""Verify raw samples and unchanged instructions in the hot-loop alignment control."""
from collections import Counter
from pathlib import Path
import json
from statistics import median
import sys

from attribute_packed_exponent_maxima import disassemble
from recover_workers import digest, read, write


stem, parent = sys.argv[1:3]
folder = Path(stem + "-loop-placement")
plan = read(folder / "plan.json")
result = read(folder / "results.json")
assert result["plan_sha256"] == digest(folder / "plan.json")
assert result["observations_sha256"] == digest(folder / "observations.jsonl")
assert plan["original_sha256"] == digest(Path(stem + "-matched/results.json"))
proof = read(Path(stem + "-proof/results.json"))
observation = [json.loads(line) for line in (folder / "observations.jsonl").read_text().splitlines()]
assert len(observation) == 48 * 6
for row, (block, (key, order)) in zip(
    observation, ((i, visit) for i, block in enumerate(plan["schedule"]) for visit in block),
    strict=True,
):
    assert (row["block"], row["key"], row["order"]) == (block, key, order)
    assert list(row["time_ns"]) == list(order)

audit = {}
for key, pair in plan["actors"].items():
    kernel, size, lane, mode = key.split("/")
    assert kernel == "backprop" and mode == "loop"
    case = "/".join((kernel, size))
    offsets = []
    for role, side, name in (("A", "before", parent), ("B", "after", stem)):
        recipe = proof[case][side]
        saved = Path(name + "-qualified", case, "original", "entry.o")
        assert digest(saved) == recipe["object"]
        actor = pair[role]
        binary = Path(actor["path"], actor["binary"])
        assert digest(binary) == actor["binary_sha256"]
        linked = binary.parent / "entry.o"
        assert digest(linked) == actor["object_sha256"]
        if role == "A":
            assert linked.read_bytes() == saved.read_bytes()
        else:
            x, y = saved.read_bytes(), linked.read_bytes()
            assert len(x) == len(y)
            [slot] = [i for i, (a, b) in enumerate(zip(x, y, strict=True)) if a != b]
            assert (x[slot], y[slot]) == (7, 2)
        _, original_words, _ = disassemble(saved, folder / f"{size}-{lane}-{role}-object.asm")
        address, words, _ = disassemble(binary, folder / f"{size}-{lane}-{role}-linked.asm")
        assert address == actor["entry_address"]
        assert all(words[pc] == original_words[pc] for pc in recipe["pc"])
        offsets.append(address + recipe["pc"][0])
    assert offsets[0] == offsets[1]
    triplets = [row for row in observation if row["key"] == key]
    assert len(triplets) == 48 and sorted(Counter(row["order"] for row in triplets).values()) == [8] * 6
    a, b, c = [median(row["time_ns"][role] for row in triplets) for role in "ABC"]
    stats = result["cases"][key]
    assert [stats[n]["ratio"] for n in ("baseline", "candidate", "speedup")] == [a / c, b / c, a / b]
    audit[case + "/" + lane] = dict(
        hot_loop_address=hex(offsets[0]), speedup=stats["speedup"], before=stats["baseline"], after=stats["candidate"],
    )
    print(case, lane, hex(offsets[0]), f"{a/c:.3f}× → {b/c:.3f}×", f"{(a/b-1)*100:+.1f}%", flush=True)
write(Path(stem + "-loop-audit.json"), audit)
