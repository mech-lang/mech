"""Time the exact original workers with their hot stencil loops aligned."""
from collections import Counter, defaultdict
from itertools import permutations
import json
from pathlib import Path
from random import Random
from statistics import median
import sys

from align_macho_text import relink_source
from audit_typed_fold_literals import check_root_region
from check_sparse_placement import PAGE, worker
from recover_workers import digest, expected, read, write
from time_recovered_matrix import measures, sample, KEYS, PAIRS

parent, stem = sys.argv[1:]
out = Path(stem + "-aligned-arithmetic").resolve()
out.mkdir()
primary = Path(stem + "-matched")
plan = read(primary / "plan.json")
proof = read(Path(stem + "-proof/emitted.json"))
actors, fixtures, placement = {}, {}, {}


def checked_loop(actor, fact, role):
    binary = Path(actor["path"], actor["binary"])
    assert digest(binary) == actor["binary_sha256"]
    address, _ = check_root_region(binary, fact, role)
    return address + fact["arithmetic"][role]["first"]


for case, fact in proof.items():
    fixtures[case] = expected(case)
    original = {role: Path(name + "-qualified", case, "original").resolve()
                for role, name in (("A", parent), ("B", stem))}
    for role in "AB":
        assert digest(original[role] / "entry.o") == fact["objects"][role]
    moved, alignment_hash = relink_source(original["B"], out / case / "relink-source")
    for lane in ("whole", "entry"):
        cohort = plan["actors"][lane][case].copy()
        # Use an independent fixed anchor with room for either direction
        # of correction. A primary entry can land at a page boundary.
        for role in "AB":
            anchored = worker(original[role], role, lane, 0x2f80,
                              out / case / lane / "anchor", fixtures[case], fact["objects"][role])
            assert anchored["output_sha256"] == cohort[role]["output_sha256"]
            cohort[role] = anchored
        receipt = {role: checked_loop(cohort[role], fact, role) for role in "AB"}
        target = receipt["A"]
        pad = 0x2f80 + target - receipt["B"]
        for attempt in range(4):
            assert 0 < pad <= PAGE and pad % 4 == 0, (case, lane, pad)
            revised = worker(moved, "B", lane, pad, out / case / lane / str(attempt),
                             fixtures[case], alignment_hash)
            assert revised["output_sha256"] == cohort["B"]["output_sha256"]
            position = checked_loop(revised, fact, "B")
            if position == target:
                break
            pad += target - position
        else:
            raise AssertionError((lane, case, "failed to match hot instruction addresses"))
        cohort["B"] = revised
        actors[lane, case] = cohort
        placement[f"{lane}/{case}"] = dict(address=hex(target), original=receipt, candidate_pad=pad,
                                           alignment_only_object_sha256=alignment_hash, actors=cohort)
        print(lane, case, f"matched arithmetic loop at {target:#x}", flush=True)

rng = Random(917506)
orders = {key: ["".join(order) for order in permutations("ABC")] * 8 for key in actors}
for orders_for_case in orders.values():
    rng.shuffle(orders_for_case)
schedule = []
for block in range(48):
    order = list(actors)
    rng.shuffle(order)
    schedule.append([(*key, orders[key][block]) for key in order])
schedule_path = out / "plan.json"
write(schedule_path, dict(baseline=plan["baseline"], candidate=plan["candidate"], schedule=schedule,
                          primary_plan_sha256=digest(primary / "plan.json"), workers=placement))
rows = defaultdict(list)
path = out / "observations.jsonl"
with path.open("x") as f:
    for block, visits in enumerate(schedule):
        for lane, case, order in visits:
            values = {role: sample(role, actors[lane, case][role], lane, fixtures[case]) for role in order}
            rows[lane, case].append(values)
            print(json.dumps(dict(block=block, lane=lane, case=case, order=order, time_ns=values)),
                  file=f, flush=True)

boot = Random(917507)
draws = [boot.choices(range(48), k=48) for _ in range(10_000)]
results = {}
for (lane, case), block in rows.items():
    assert len(block) == 48 and sorted(Counter("".join(row) for row in block).values()) == [8] * 6
    result = measures(block, draws)
    point = {role: median(row[role] for row in block) for role in "ABC"}
    assert all(result[key]["ratio"] == point[num] / point[den]
               for key, (num, den) in zip(KEYS, PAIRS, strict=True))
    results[lane + "/" + case] = result
    print(lane, case, result["speedup"], flush=True)
assert sum(map(len, rows.values())) == 48 * len(actors)
write(out / "results.json", dict(cases=results, plan_sha256=digest(schedule_path),
                                 observation_sha256=digest(path)))
