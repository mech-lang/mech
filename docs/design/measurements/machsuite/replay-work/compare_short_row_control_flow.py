"""Compare the two emitted suffix schedules at the same reached loop address."""
from collections import Counter, defaultdict
from itertools import permutations, product
from pathlib import Path
from random import Random
from statistics import median
import json
import re
import subprocess
import sys

from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, expected, read, write
from time_recovered_matrix import measures, sample

first, revised = sys.argv[1:3]
out = Path(revised + "-control-flow-diagnostic")
out.mkdir()
archives = {role: Path(stem + "-matched") for role, stem in (("A", first), ("B", revised))}
manifests = {role: read(path / "plan.json") for role, path in archives.items()}
receipts = {role: read(path / "results.json") for role, path in archives.items()}
assert receipts["A"]["candidate"] != receipts["B"]["candidate"]
assert receipts["A"]["baseline"] == receipts["B"]["baseline"]
jobs = [("ellpack/" + size, lane) for size, lane in
        product(("small", "stock", "large"), ("whole", "entry"))]
actors = {}
locations = {}
fixtures = {case: expected(case) for case, _ in jobs}
for case, lane in jobs:
    tag = case + "/" + lane
    actors[tag] = {role: manifests[role]["actors"][lane][case]["B"] for role in "AB"}
    control = manifests["A"]["actors"][lane][case]["C"]
    assert control == manifests["B"]["actors"][lane][case]["C"]
    actors[tag]["C"] = control
    sites = {}
    for role, stem in (("A", first), ("B", revised)):
        env = actors[tag][role]
        assert env["output_sha256"] == manifests[role]["actors"][lane][case]["A"]["output_sha256"]
        binary = Path(env["path"], env["binary"])
        assert digest(binary) == env["binary_sha256"]
        sub = subprocess.check_output([OBJDUMP, "-d", "--disassemble-symbols=_.Lfn6", binary],
                                      text=True)
        base = int(re.search(r"(?m)^([0-9a-f]+) <_\.Lfn6>:", sub)[1], 16)
        audit = read(Path(stem + "-proof/results.json"))[case]
        assert audit["timed"][lane + "/primary"]["leaf"]["B"] == base
        sites[role] = base + audit["candidate"]["head"]
    assert len(set(sites.values())) == 1
    assert actors[tag]["A"]["entry_address"] == actors[tag]["B"]["entry_address"]
    assert actors[tag]["A"]["binary_sha256"] != actors[tag]["B"]["binary_sha256"]
    locations[tag] = dict(loop_address=hex(sites["A"]), entry_address=hex(actors[tag]["A"]["entry_address"]))

rng = Random(390714)
orders = {tag: ["".join(ab) for ab in permutations("ABC")] * 8 for tag in actors}
for order in orders.values():
    rng.shuffle(order)
schedule = []
for n in range(48):
    order = list(actors)
    rng.shuffle(order)
    schedule.append([(tag, orders[tag][n]) for tag in order])
plan = out / "plan.json"
write(plan, dict(compilers={r: d["candidate"] for r, d in receipts.items()}, workers=actors,
                 comparison_sha256={r: digest(a / "results.json") for r, a in archives.items()},
                 schedule=schedule, matched_addresses=locations))
log = out / "observations.jsonl"
rows = defaultdict(list)
with log.open("x") as fh:
    for block, steps in enumerate(schedule):
        for tag, order in steps:
            case, lane = tag.rsplit("/", 1)
            values = {role: sample(role, actors[tag][role], lane, fixtures[case]) for role in order}
            rows[tag].append(values)
            print(json.dumps(dict(block=block, tag=tag, order=order, time_ns=values)), file=fh, flush=True)
draws = [rng.choices(range(48), k=48) for _ in range(10_000)]
result = {}
for tag, observations in rows.items():
    assert len(observations) == 48 and sorted(Counter("".join(x) for x in observations).values()) == [8] * 6
    est = measures(observations, draws)
    values = [median(row[role] for row in observations) for role in "ABC"]
    assert [est[k]["ratio"] for k in ("baseline", "candidate", "speedup")] == [
        values[0] / values[2], values[1] / values[2], values[0] / values[1]]
    print(tag, [round(100*(i-1), 2) for i in (est["speedup"]["ratio"], *est["speedup"]["ci95"])], flush=True)
    result[tag] = est
write(out / "results.json", dict(cases=result, plan_sha256=digest(plan), observations_sha256=digest(log)))
