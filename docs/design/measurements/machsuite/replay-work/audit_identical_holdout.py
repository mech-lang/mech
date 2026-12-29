"""Check every sealed holdout observation and the byte-identical workers."""
import json
from pathlib import Path
import sys

from audit_shared_right_lane_products import verify_ratios
from recover_workers import digest, read, write

[stem] = sys.argv[1:]
folder = Path(stem+"-holdout-matched")
plan, result = (read(folder / file) for file in ("plan.json","results.json"))
path = folder/"observations.jsonl"
assert result["plan_sha256"] == digest(folder/"plan.json")
assert result["observation_sha256"] == digest(path)
assert result["selection_sha256"] == digest(Path(stem+"-selection.json"))
records = [json.loads(line) for line in path.read_text().splitlines()]
expected = [(i,lane,case,order) for i,block in enumerate(plan["schedule"])
            for lane,case,order in block]
assert [(r["block"],r["boundary"],r["case"],r["order"]) for r in records] == expected
assert len(records) == 864
facts = {}
for case, boundaries in plan["actors"].items():
    for lane, actors in boundaries.items():
        hashes = {role:digest(Path(actor["path"],actor["binary"])) for role,actor in actors.items()}
        assert all(hashes[role] == actor["binary_sha256"] for role,actor in actors.items())
        assert hashes["A"] == hashes["B"]
        variables = [r["duration_ns"] for r in records
                     if r["case"] == case and r["boundary"] == lane]
        verify_ratios(variables,result[lane]["cases"][case])
        facts[lane+"/"+case] = hashes
write(Path(stem+"-proof/holdout.json"),dict(actors=facts,verified_rows=len(records)))
print("864 frozen holdout triplets verified with byte-identical Mech workers.")
