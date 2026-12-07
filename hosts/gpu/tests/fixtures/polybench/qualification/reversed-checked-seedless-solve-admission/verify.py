"""Recompute the predeclared parity scores from paired timing observations."""
from collections import defaultdict
from decimal import Decimal
import gzip
import hashlib
import json
from pathlib import Path
from statistics import geometric_mean, median
import sys


root = Path(__file__).resolve().parent
holdout = len(sys.argv) == 2 and sys.argv[1] == "holdout"
assert len(sys.argv) == (2 if holdout else 1)
split = json.loads((root.parent.parent / "optimization-protocol-reversed.json").read_text())
study = root / ("parity-holdout" if holdout else "extended-confirmation")
plan_file = study / ("freeze.json" if holdout else "plan.json")
manifest = json.loads(plan_file.read_text())
scores = json.loads((study / "pooled.json").read_text())
section = "holdout" if holdout else "optimization"
programs = split[section]
assert len(set(programs)) == 15
sweeps = manifest["plans"]
assert len(sweeps) == (3 if holdout else 18)
plans = []
for index, record in enumerate(sweeps, 1):
    folder = study / f"sweep-{index:02d}"
    raw = (folder / "plan.json").read_bytes()
    fingerprint = hashlib.sha256(raw).hexdigest()
    assert fingerprint == record["sha256"]
    plans.append((folder, json.loads(raw), fingerprint))

for kind in ("whole", "entry"):
    stage = f"{section}-{kind}"
    estimates = defaultdict(list)
    snapshots = []
    identities = None
    for folder, plan, fingerprint in plans:
        definition = plan["stages"][stage]
        assert definition["scope"] == definition["population"] == programs
        actors = plan["actors"][definition["lane"]]
        hashes = {case: {role: actor["sha256"] for role, actor in roles.items()}
                  for case, roles in actors.items()}
        if identities is None:
            identities = hashes
        assert hashes == identities
        lane = folder / stage
        result = json.loads((lane / "result.json").read_text())
        raw = gzip.decompress((lane / "observations.jsonl.gz").read_bytes())
        assert result["observations_sha256"] == hashlib.sha256(raw).hexdigest()
        assert result["plan_sha256"] == fingerprint
        assert result["coverage"] == result["population"] == 15
        observations = defaultdict(lambda: defaultdict(list))
        for line in raw.splitlines():
            row = json.loads(line, parse_float=Decimal)
            name, role = row["case"], row["actor"]
            assert row["binary_sha256"] == hashes[name][role]
            duration = row["seconds"] * 10**9
            observations[name][role].append(round(duration) if kind == "whole" else duration)
        assert set(observations) == set(programs)
        wins, ties, previous_wins = [], [], []
        sweep = {}
        for name in programs:
            roles = observations[name]
            assert set(roles) == set("ABC") and all(len(values) == 24 for values in roles.values())
            previous, current, c = (median(roles[role]) for role in "ABC")
            ratios = float(previous / c), float(current / c)
            estimates[name].append(ratios)
            sweep[name] = ratios
            if "programs" in result:
                for field, ratio in zip(("previous_ratio", "new_ratio"), ratios):
                    assert abs(ratio - result["programs"][name][field]) < 1e-12
            if ratios[0] < 1:
                previous_wins.append(name)
            if ratios[1] < 1:
                wins.append(name)
            elif ratios[1] == 1:
                ties.append(name)
        for at, field in enumerate(("previous_ratio", "new_ratio")):
            aggregate = geometric_mean(ratios[at] for ratios in sweep.values())
            assert abs(aggregate - result["aggregate"][field]) < 1e-12
        if holdout:
            snapshots.append({"sweep": folder.name, "previous_wins": previous_wins, "current_wins": wins})
        else:
            snapshots.append({"sweep": folder.name, "wins": wins, "ties": ties})
    fields = ("previous_ratio", "new_ratio")
    pooled = {name: dict(zip(fields, map(geometric_mean, zip(*ratios))))
              for name, ratios in estimates.items()}
    aggregate = {field: geometric_mean(row[field] for row in pooled.values()) for field in fields}
    current = [name for name in programs if pooled[name]["new_ratio"] < 1]
    archived = {"aggregate": aggregate, "programs": pooled, "snapshots": snapshots}
    if holdout:
        archived["previous_wins"] = [name for name in programs if pooled[name]["previous_ratio"] < 1]
        archived["current_wins"] = current
    else:
        archived["wins"] = current
    assert scores[stage] == archived, stage
    print(stage, f"{len(current)}/15", f"{aggregate['new_ratio']:.4f}×")
