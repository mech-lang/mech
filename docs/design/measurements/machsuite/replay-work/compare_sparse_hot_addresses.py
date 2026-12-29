"""Diagnose fixed-row timing while aligning the numerical loop across both arms."""
from argparse import ArgumentParser
from collections import Counter, defaultdict
from itertools import permutations
from pathlib import Path
from random import Random
from statistics import median
import json
import re
import subprocess

from align_macho_text import relink_source
from check_sparse_placement import PAGE, worker
from profile_radix_hot_paths import OBJDUMP
from recover_workers import expected, read, write, digest
from time_recovered_matrix import measures, sample

cli = ArgumentParser(description=__doc__)
cli.add_argument("parent")
cli.add_argument("trial")
cli.add_argument("--case", choices=("small", "stock", "large"), action="append", required=True)
cli.add_argument("--align-to", choices=("A", "B"), default="A")
args = cli.parse_args()
anchor = args.align_to
moving = "B" if anchor == "A" else "A"
out = Path(args.trial + ("-hot-address" if anchor == "A" else "-hot-address-reciprocal")).resolve()
out.mkdir()
source = Path(args.trial + "-matched")
main = read(source / "results.json")
primary = read(source / "plan.json")["actors"]
proof = read(Path(args.trial + "-proof/results.json"))
jobs = {}
receipts = {}
seeds = {}

def words(binary):
    text = subprocess.check_output([OBJDUMP, "-d", "--disassemble-symbols=_.Lfn6", binary], text=True)
    matches = re.findall(r"(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+", text)
    assert matches
    return int(matches[0][0], 16), [value for _, value in matches]

for size in args.case:
    case = "ellpack/" + size
    base, selected = proof[case]["baseline"], proof[case]["candidate"]
    origins = {"A": base.get("loop_head", base.get("loop_first_hint", 0) - 8), "B": selected["head"]}
    assert min(origins.values()) > 0 and origins["A"] != origins["B"]
    original = {role: Path(compiler + "-qualified", case, "original") for role, compiler
                in (("A", args.parent), ("B", args.trial))}
    patched, modified_object = relink_source(original[moving], out / size / "relink-source")
    marker_words = {role: words(folder / "entry.o")[1] for role, folder in original.items()}
    delta = origins[anchor] - origins[moving]
    seeds[case] = expected(case)
    for lane in ("whole", "entry"):
        before, after = (primary[lane][case][x] for x in "AB")
        base_pad = before["entry_address"] % PAGE or PAGE
        assert before["entry_address"] == after["entry_address"]
        a_binary = Path(before["path"], before["binary"])
        assert digest(a_binary) == before["binary_sha256"]
        a_leaf, a_words = words(a_binary)
        assert a_words[:len(marker_words["A"])] == marker_words["A"]
        b_binary = Path(after["path"], after["binary"])
        assert digest(b_binary) == after["binary_sha256"]
        b_leaf, b_words = words(b_binary)
        assert b_words[:len(marker_words["B"])] == marker_words["B"]
        assert a_leaf == b_leaf
        hot = a_leaf + origins[anchor]
        actors = {"A": before, "B": after, "C": primary[lane][case]["C"]}
        pad = base_pad + delta
        for n in range(4):
            assert 0 < pad <= PAGE and pad % 4 == 0
            revised = worker(patched, moving, lane, pad, out / size / lane / str(n), seeds[case], modified_object)
            leaf, insns = words(Path(revised["path"], revised["binary"]))
            assert insns[:len(marker_words[moving])] == marker_words[moving]
            assert revised["output_sha256"] == actors[moving]["output_sha256"]
            moved = leaf + origins[moving]
            if moved == hot:
                break
            pad += hot - moved
        else:
            raise AssertionError((case, lane, "unable to align the two hot addresses"))
        job = (case, lane)
        actors[moving] = revised
        jobs[job] = actors
        receipts[f"{case}/{lane}"] = dict(anchor=anchor, initial_leaf=hex(a_leaf), revised_leaf=hex(leaf),
            hot_address=hex(hot), previous_main_entry=hex(before["entry_address"]),
            revised_placement=hex(revised["entry_address"]), file_alignment_only_sha256=modified_object,
            origins=origins, attempts=n + 1, actors=jobs[job])

rng = Random(917506)
orders = {k: ["".join(order) for order in permutations("ABC")] * 8 for k in jobs}
for order in orders.values():
    rng.shuffle(order)
schedule = []
for n in range(48):
    order = list(jobs)
    rng.shuffle(order)
    schedule.append([(*job, orders[job][n]) for job in order])
plan = out / "plan.json"
write(plan, dict(baseline=main["baseline"], candidate=main["candidate"],
                 comparison_sha256=digest(source / "results.json"), schedule=schedule, workers=receipts))
record = out / "observations.jsonl"
rows = defaultdict(list)
with record.open("x") as fh:
    for block, steps in enumerate(schedule):
        for case, lane, order in steps:
            values = {role: sample(role, jobs[case, lane][role], lane, seeds[case]) for role in order}
            rows[case, lane].append(values)
            print(json.dumps(dict(block=block, case=case, lane=lane, order=order, time_ns=values)), file=fh, flush=True)
boot = Random(917507)
draws = [boot.choices(range(48), k=48) for _ in range(10_000)]
results = {}
for (case, lane), block in rows.items():
    assert len(block) == 48 and sorted(Counter("".join(x) for x in block).values()) == [8] * 6
    result = measures(block, draws)
    results[case + "/" + lane] = result
    vals = [median(bl[role] for bl in block) for role in "ABC"]
    assert [result[key]["ratio"] for key in ("baseline", "candidate", "speedup")] == [
        vals[0] / vals[2], vals[1] / vals[2], vals[0] / vals[1]]
    s = result["speedup"]
    print(case, lane, *(round(100*(f-1), 3) for f in (s["ratio"], *s["ci95"])), flush=True)
write(out / "results.json", dict(cases=results, plan_sha256=digest(plan), observations_sha256=digest(record)))
