"""Test the documented stock reversal with the padding transfer aligned in each direction."""
from collections import Counter
from itertools import permutations
from pathlib import Path
from random import Random
import json
import sys

from align_macho_text import relink_source
from attribute_window import decode
from audit_shared_sparse_tails import disassemble, leaf
from check_sparse_placement import PAGE, worker
from recover_workers import digest, expected, read, write
from time_recovered_matrix import measures, sample

parent, trial = sys.argv[1:]
fixture = expected("ellpack/stock")
qualified = {role: Path(stem+"-qualified", "ellpack/stock/original")
             for role, stem in zip("AB", (parent, trial), strict=True)}
folder = Path(trial + "-placement-stock")
original = read(folder / "plan.json")["actors"]["entry/2e80"]
results = read(folder / "results.json")
assert results["plan_sha256"] == digest(folder / "plan.json")
assert results["observations_sha256"] == digest(folder / "observations.jsonl")
out = Path(trial + "-stock-padding-aligned").resolve()
out.mkdir()
words, origins, starts = {}, {}, {}
for role in "AB":
    actor = original[role]
    binary = Path(actor["path"], actor["binary"])
    assert digest(binary) == actor["binary_sha256"]
    assert digest(qualified[role] / "entry.o") == actor["object_sha256"]
    body = disassemble(binary)
    starts[role], words[role] = leaf(body)
    assert words[role] == leaf(disassemble(qualified[role] / "entry.o"))[1]
    code = decode(body)
    origins[role] = min(pc for pc, (op, operand) in code.items()
                        if op == "mov.d" and operand.startswith("x")
                        and code.get(pc-4, ("",""))[0] == "umaxp.4s")
assert starts["A"] == starts["B"]
assert origins["A"] != origins["B"]

pairs = {}
layouts = {}
for anchor, moving in (("A", "B"), ("B", "A")):
    anchor_hot = starts[anchor] + origins[anchor]
    who = original[anchor]
    modified, object_sha = relink_source(qualified[moving], out / anchor / "source")
    pad = who["entry_address"] % PAGE + origins[anchor] - origins[moving]
    for attempt in range(4):
        assert 0 < pad < PAGE and pad % 4 == 0
        actor = worker(modified, moving, "entry", pad, out / anchor / str(attempt), fixture, object_sha)
        new_leaf, code = leaf(disassemble(Path(actor["path"], actor["binary"])))
        assert code == words[moving]
        moved = new_leaf + origins[moving]
        if moved == anchor_hot:
            break
        pad += anchor_hot - moved
    else:
        raise RuntimeError("could not align the padding transfer")
    assert actor["output_sha256"] == original[moving]["output_sha256"]
    pairs[anchor] = {**original, moving: actor}
    layouts[anchor] = dict(padding_transfer=hex(anchor_hot), entries={r:hex(a["entry_address"])
                          for r, a in pairs[anchor].items() if r != "C"},
                          leaves={anchor:hex(starts[anchor]), moving:hex(new_leaf)})
    print(anchor, layouts[anchor], flush=True)

rng = Random(35_101_929)
orders = {mode: ["".join(order) for order in permutations("ABC")] * 8 for mode in pairs}
for order in orders.values():
    rng.shuffle(order)
    assert set(Counter(order).values()) == {8}
schedule = [[(mode, orders[mode][block]) for mode in rng.sample(list(pairs), k=2)]
            for block in range(48)]
plan = out / "plan.json"
write(plan,dict(layouts=layouts, actors=pairs, schedule=schedule, original_origins=origins,
                placement_result_sha256=digest(folder / "results.json")))
log = out / "observations.jsonl"
samples = {mode: [] for mode in pairs}
with log.open("x") as fp:
    for block, jobs in enumerate(schedule):
        for mode, order in jobs:
            reading = {role: sample(role, pairs[mode][role], "entry", fixture) for role in order}
            samples[mode].append(reading)
            print(json.dumps(dict(block=block, anchor=mode, order=order, times=reading)), file=fp, flush=True)
rng = Random(35_101_930)
draws = [rng.choices(range(48), k=48) for _ in range(10_000)]
result = {anchor: measures(rows, draws) for anchor, rows in samples.items()}
write(out / "results.json",dict(cases=result, plan_sha256=digest(plan), observations_sha256=digest(log)))
for anchor, row in result.items():
    print(anchor, row, flush=True)
