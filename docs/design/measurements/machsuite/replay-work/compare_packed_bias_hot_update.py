"""Compare Backprop with the unchanged weight-update loop at matched addresses."""
from pathlib import Path
from itertools import permutations
from random import Random
import json
import sys

from audit_packed_column_bias import LANES, SIZES, update_loop
from check_sparse_placement import PAGE, worker
from recover_workers import digest, expected, read, write
from time_recovered_matrix import measures, sample

stem = sys.argv[1]
out = Path(stem + "-hot-update").resolve()
out.mkdir()
primary = Path(stem + "-matched")
plan = read(primary / "plan.json")
audit = read(Path(stem + "-proof/timed.json"))
proof = read(Path(stem + "-proof/emitted.json"))
actors = {}
fixtures = {}
for size in SIZES:
    case = "backprop/" + size
    original = Path(stem + "-qualified", case, "original").resolve()
    fixtures[case] = expected(case)
    for lane in LANES:
        primary_actors = plan["actors"][lane][case]
        checked = audit[lane + "/" + case]["actors"]
        delta = checked["B"]["update_address"] - checked["A"]["update_address"]
        pad = (checked["B"]["entry_address"] - delta) % PAGE
        assert pad and pad % 128 == 0
        changed = worker(original, "B", lane, pad, out / size, fixtures[case],
                         proof[case]["text"]["B"]["object_sha256"])
        assert changed["output_sha256"] == primary_actors["B"]["output_sha256"]
        binary = Path(changed["path"], changed["binary"])
        hot = update_loop(binary, proof[case]["update_loops"]["B"]["symbol"])
        assert hot["words"] == proof[case]["update_loops"]["A"]["words"]
        assert hot["address"] == checked["A"]["update_address"]
        actors[lane, case] = {**primary_actors, "B": changed}
        print(lane, case, f"weight-update loop matched at {hot['address']:#x}", flush=True)
rng = Random(5619713)
orders = {key: ["".join(order) for order in permutations("ABC")] * 8 for key in actors}
for group in orders.values():
    rng.shuffle(group)
schedule = []
for block in range(48):
    visit = list(actors)
    rng.shuffle(visit)
    schedule.append([(lane, case, orders[lane, case][block]) for lane, case in visit])
write(out / "plan.json", dict(
    baseline=plan["baseline"], candidate=plan["candidate"], schedule=schedule,
    primary_plan_sha256=digest(primary / "plan.json"),
    actors={lane + "/" + case: group for (lane, case), group in actors.items()},
))
rows = {key: [] for key in actors}
log = out / "observations.jsonl"
with log.open("x") as capture:
    for block, visits in enumerate(schedule):
        for lane, case, order in visits:
            group = {role: sample(role, actors[lane, case][role], lane, fixtures[case])
                     for role in order}
            rows[lane, case].append(group)
            record = dict(block=block, lane=lane, case=case, order=order, time_ns=group)
            print(json.dumps(record), file=capture, flush=True)
rng = Random(5619714)
draws = [rng.choices(range(48), k=48) for _ in range(10000)]
assert len(log.read_text().splitlines()) == 288
values = {lane + "/" + case: measures(group, draws) for (lane, case), group in rows.items()}
write(out / "results.json", dict(cases=values, plan_sha256=digest(out / "plan.json"),
                                observations_sha256=digest(log)))
for k, row in values.items():
    print(k, row["speedup"], flush=True)
