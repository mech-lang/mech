"""Profile the matched root and the new native column leaf at their timed addresses."""
from argparse import ArgumentParser
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re

from audit_outlined_column_products import leaf_assembly
from audit_shared_right_lane_products import disassemble, machine_words
from attribute_window import decode
from profile_backprop_regression import link, profile
from recover_workers import digest, read, write

cli = ArgumentParser(description=__doc__)
cli.add_argument("trial")
args = cli.parse_args()
s = args.trial
proof = read(Path(s + "-proof/emitted.json"))
timed = read(Path(s + "-proof/timed.json"))["primary"]
actors = read(Path(s + "-matched/plan.json"))["actors"]["entry"]
repetitions = {"stock": 1200, "large": 600}
out = Path(s + "-warm-profile")
jobs = {(size, role): actors["backprop/" + size][role] for size in repetitions for role in "AB"}


def prepare(key):
    size, role = key
    case = "backprop/" + size
    actor = jobs[key]
    folder = out / size / role
    root, folds = link(actor, folder)
    binary = folder / "mech-entry"
    entry, actual = machine_words(disassemble(binary))
    assert entry == actor["entry_address"]
    receipt = proof[case]
    verified = timed["entry/" + case]
    assert actor["binary_sha256"] == verified["binaries"][role]
    if role == "B":
        asm = leaf_assembly(binary)
        (folder / "column-leaf.asm").write_text(asm)
        addr, leaf_words = machine_words(asm)
        assert hex(addr) == verified["leaf"]
        assert all(leaf_words[int(pc)] == word for pc, word in receipt["leaf_words"].items())
        leaf = {addr - entry + pc: value for pc, value in decode(asm).items()}
        a, b = receipt["leaf_loop"]
        regions = [(addr - entry + a, addr - entry + b), *receipt["residual_inline_loops"]]
    else:
        assert all(actual[int(pc)] == word for pc, word in receipt["baseline_words"].items())
        leaf = {}
        regions = receipt["baseline_loops"]
    return key, dict(folder=folder, assembly=(root | leaf, folds), leaf=leaf,
                     regions=regions, root=root, binary_sha256=digest(binary))


with ThreadPoolExecutor(max_workers=2) as pool:
    paths = dict(pool.map(prepare, jobs))

result = {}
record = re.compile(r"^1 (\d+) (-?\d+) ")
for size, repeats in repetitions.items():
    for role, period in (("A", 173), ("B", 173), ("B", 277), ("A", 277)):
        p = paths[size, role]
        actor = jobs[size, role]
        measured = profile(actor, p["folder"], p["assembly"], repeats, period)
        raw = p["folder"] / f"samples-{period}.txt"
        hits = Counter()
        for line in raw.read_text().splitlines():
            if match := record.match(line):
                hits[int(match[2])] += int(match[1])
        total = sum(hits.values())
        assert total == sum(measured["symbols"].values())
        leaf = sum(hits[pc] for pc in p["leaf"])
        if role == "B":
            assert leaf > 0
        loops = []
        for lo, hi in p["regions"]:
            op_samples = Counter()
            for pc in range(lo, hi + 4, 4):
                op_samples[p["assembly"][0][pc][0]] += hits[pc]
            loops.append(dict(start=hex(lo), end=hex(hi), samples=sum(op_samples.values()), op_samples=op_samples))
        count = sum(region["samples"] for region in loops)
        result[f"{size}/{role}/{period}"] = dict(
            overall_entry_samples=total, ordered_dot_samples=count, ordered_dot_share=count/total,
            dot_loops=loops, column_leaf_samples=leaf, column_leaf_share=leaf/total,
            root_samples=sum(hits[pc] for pc in p["root"]),
            timed_actor_sha256=actor["binary_sha256"], profile_binary_sha256=p["binary_sha256"],
            samples_sha256=digest(raw),
        )
        print(size, role, period, total, count, leaf, flush=True)
write(out / "attribution.json", result)
