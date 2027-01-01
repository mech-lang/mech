"""Verify frozen comparisons and pool two independent A/B/C observations at each boundary."""
from hashlib import file_digest
from math import sqrt
from pathlib import Path
from random import Random
from statistics import median
import json
import runpy
from types import SimpleNamespace

HERE = Path(__file__).resolve().parent
def read(path):
    return json.loads(path.read_text())

def check(ref):
    path = Path(ref["path"])
    with path.open("rb") as f:
        assert file_digest(f, "sha256").hexdigest() == ref["sha256"]
    return path

def verify_and_pool(ref):
    path = check(ref)
    plan = read(path)
    sources = {k: check(v) for k,v in plan["sources"].items()}
    verify_stage = runpy.run_path(str(sources["runner"]))["measure_stage"]
    outcome = {}
    for lane in ("whole", "entry"):
        arms = plan["actors"][lane][plan["case"]]
        sweeps = []
        for repetition in ("first", "second"):
            key = f"{repetition}-{lane}"
            verify_stage(SimpleNamespace(out=path.parent, stage=key, action="verify",
                                         plan_sha256=ref["sha256"], save_process_output=True), plan, sources)
            observations = path.parent / key / "observations.jsonl"
            blocks = [{} for _ in range(24)]
            for raw in observations.read_text().splitlines():
                row = json.loads(raw)
                who = row["actor"]
                assert row["binary_sha256"] == arms[who]["sha256"]
                block = blocks[row["block"]]
                assert who not in block
                block[who] = row["seconds"]
            assert len(blocks) == 24 and all(set(row) == set("ABC") for row in blocks)
            sweeps.append(blocks)
        points = [{r: median(row[r] for row in blocks) for r in "ABC"} for blocks in sweeps]
        ratios = [sqrt((points[0][r]/points[0]["C"]) * (points[1][r]/points[1]["C"])) for r in "AB"]
        rng = Random(f"{plan['case']}:{plan['placement']}:{lane}")
        def draw():
            ratios = []
            for blocks in sweeps:
                sample = [blocks[start+rng.randrange(6)] for start in range(0,24,6) for _ in range(6)]
                ratios.append(median(row["A"] for row in sample) / median(row["B"] for row in sample))
            return sqrt(ratios[0]*ratios[1])
        draws = sorted(draw() for _ in range(20000))
        outcome[lane] = {
            "previous_ratio": ratios[0], "new_ratio": ratios[1],
            "speedup_percent": 100*(ratios[0]/ratios[1]-1),
            "speedup_interval95_percent": [(draws[i]-1)*100 for i in (499, 19499)],
        }
    print(plan["case"], plan["placement"], outcome, flush=True)
    return plan["case"], plan["placement"], outcome

freeze = read(HERE / "freeze.json")
check(freeze["driver"])
results = {}
for ref in freeze["plans"]:
    case, set_name, outcome = verify_and_pool(ref)
    results.setdefault(case, {})[set_name] = outcome
(HERE / "pooled.json").write_text(json.dumps(results, indent=2, allow_nan=False) + "\n")
