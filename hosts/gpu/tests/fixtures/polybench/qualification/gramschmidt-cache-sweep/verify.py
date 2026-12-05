"""Recompute the diagnostic point estimates and paired cache-sweep effects."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import random
from statistics import median

here = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--official-plan", type=Path,
    default=here.parent / "complete-and-inner-compact-shadow-entry/plan.json")
args = parser.parse_args()
actors = json.loads((here / "actors.json").read_text())
official = args.official_plan.read_bytes()
assert hashlib.sha256(official).hexdigest() == actors["published_plan_sha256"]
plan = json.loads(official)["actors"]["whole"]["gramschmidt"]
assert actors["actors"]["mech-cold"] == plan["B"]["sha256"]
assert actors["actors"]["c-cold"] == plan["C"]["sha256"]

recorded = gzip.decompress((here / "observations.jsonl.gz").read_bytes())
assert hashlib.sha256(recorded).hexdigest() == actors["uncompressed_observations_sha256"]
rows = [json.loads(line) for line in recorded.splitlines()]
names = set(actors["actors"])
assert len(rows) == 48
for row in rows:
    assert len(row["order"]) == 6
    assert {"-".join(role) for role in row["order"]} == set(row["slices"]) == names
assert all(sum("-".join(row["order"][index]) == name for row in rows) == 8
           for index in range(6) for name in names)
records = [row["slices"] for row in rows]
stages = ("admission", "allocation", "seed_and_packet", "residual_seed", "upper_seed",
          "numerical", "publication", "cleanup")

def estimates(observations):
    def latency(actor, step):
        return median(row[actor][step] for row in observations)

    cold_c = latency("c-cold", "total")
    values = {}
    for mode in ("cold", "warm"):
        mech = latency("mech-" + mode, "total")
        control = latency("c-" + mode, "total")
        values[mode + "_whole_over_own_C"] = mech / control
        values[mode + "_C_over_cold_C"] = control / cold_c
        values[mode + "_marked_over_unmarked"] = latency("marked-" + mode, "total") / mech
        for stage in stages:
            values[mode + "_" + stage + "_over_cold_C"] = latency("marked-" + mode, stage) / cold_c
    return values

point = estimates(records)
published = json.loads((here / "attribution.json").read_text())
assert set(point) == set(published)
assert all(abs(value - published[key]["ratio"]) < 1e-12 for key, value in point.items())

def differences(values):
    out = {stage: values["cold_" + stage + "_over_cold_C"] - values["warm_" + stage + "_over_cold_C"]
           for stage in stages}
    out["Mech/C ratio"] = values["cold_whole_over_own_C"] - values["warm_whole_over_own_C"]
    return out

rng = random.Random("gramschmidt-cache-sweep-paired-contrasts-v1")
samples = [differences(estimates(rng.choices(records, k=len(records)))) for _ in range(6000)]
report = {
    step: {"difference": change,
           "interval95": [sorted(draw[step] for draw in samples)[i] for i in (149, 5849)]}
    for step, change in differences(point).items()
}
path = here / "paired-effects.json"
if path.exists():
    assert report == json.loads(path.read_text())
else:
    print(json.dumps(report, indent=2))
