"""Verify and summarize every recorded placement block without more measurements."""
from collections import Counter, defaultdict
import json
from pathlib import Path
from random import Random
import sys

from audit_typed_fold_literals import check_root_region
from recover_workers import digest, read, write
from time_recovered_matrix import measures

[stem] = sys.argv[1:]
folder = Path(stem + "-aligned-arithmetic")
primary = Path(stem + "-matched/plan.json")
schedule = folder / "plan.json"
obs = folder / "observations.jsonl"
p = read(schedule)
assert p["primary_plan_sha256"] == digest(primary)
q = read(primary)
assert all(p[role] == q[role] for role in ("baseline", "candidate"))
proof = read(Path(stem + "-proof/emitted.json"))
assert len(p["schedule"]) == 48
actors = {f"{lane}/{case}" for case in proof for lane in ("whole", "entry")}
for block in p["schedule"]:
    assert len(block) == len(actors)
    assert {f"{lane}/{case}" for lane, case, order in block} == actors
assert set(p["workers"]) == actors
for key, link in p["workers"].items():
    lane, case = key.split("/", 1)
    fact = proof[case]
    assert link["actors"]["C"] == q["actors"][lane][case]["C"]
    for role, actor in link["actors"].items():
        f = Path(actor["path"], actor["binary"])
        assert digest(f) == actor["binary_sha256"]
        if role == "C":
            continue
        expected = fact["objects"]["A"] if role == "A" else link["alignment_only_object_sha256"]
        assert digest(f.with_name("entry.o")) == expected
        assert actor["output_sha256"] == q["actors"][lane][case][role]["output_sha256"]
        start, _ = check_root_region(f, fact, role)
        assert start + fact["arithmetic"][role]["first"] == int(link["address"], 16)
records = [json.loads(line) for line in obs.read_text().splitlines()]
expected = [(i, lane, case, order) for i, block in enumerate(p["schedule"]) for lane, case, order in block]
assert [(r["block"], r["lane"], r["case"], r["order"]) for r in records] == expected
times = defaultdict(list)
for row in records:
    values = row["time_ns"]
    assert list(values) == list(row["order"]) and all(v > 0 for v in values.values())
    times[f"{row['lane']}/{row['case']}"].append(values)
rng = Random(917507)
draws = [rng.choices(range(48), k=48) for _ in range(10_000)]
outcomes = {}
for key, blocks in times.items():
    assert len(blocks) == 48 and sorted(Counter("".join(row) for row in blocks).values()) == [8]*6
    outcomes[key] = measures(blocks, draws)
write(folder / "results.json", dict(cases=outcomes, plan_sha256=digest(schedule),
                                    observation_sha256=digest(obs)))
print(len(records), "preplanned arithmetic-matched triplets verified", flush=True)
