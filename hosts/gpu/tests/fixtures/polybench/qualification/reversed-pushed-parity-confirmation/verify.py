"""Recompute both parity counts from the archived matched observations."""
from collections import defaultdict
from decimal import Decimal
import gzip
import hashlib
import json
from pathlib import Path
from statistics import geometric_mean, median


root = Path(__file__).resolve().parent
original = root.parent / "reversed-fused-rectangular-seed-admission" / "parity-confirmation"
fresh = root / "parity-confirmation"
result = json.loads((root / "extended-confirmation/pooled.json").read_text())
manifest = json.loads((root / "extended-confirmation/plan.json").read_text())
datasets = [(parent / f"sweep-{index:02d}") for parent in (original, fresh) for index in range(1, 10)]
assert len(manifest["planned_sweeps"]) == len(datasets) == 18
plans = []
for folder, expected in zip(datasets, manifest["planned_sweeps"]):
    raw = (folder / "plan.json").read_bytes()
    fingerprint = hashlib.sha256(raw).hexdigest()
    assert fingerprint == expected["sha256"], folder
    plans.append((folder, fingerprint, json.loads(raw)))

for stage in ("optimization-whole", "optimization-entry"):
    estimates = defaultdict(list)
    identities = None
    snapshots = []
    for folder, fingerprint, plan in plans:
        definition = plan["stages"][stage]
        cases = definition["scope"]
        assert cases == definition["population"] and len(cases) == 15
        actors = plan["actors"][definition["lane"]]
        current_identities = {
            case: {(role, record["sha256"]) for role, record in roles.items()}
            for case, roles in actors.items()
        }
        if identities is None:
            identities = current_identities
        assert current_identities == identities
        lane = folder / stage
        reported = json.loads((lane / "result.json").read_text())
        raw = gzip.decompress((lane / "observations.jsonl.gz").read_bytes())
        assert reported["observations_sha256"] == hashlib.sha256(raw).hexdigest()
        assert reported["plan_sha256"] == fingerprint
        assert reported["coverage"] == reported["population"] == 15
        observations = defaultdict(lambda: defaultdict(list))
        for line in raw.splitlines():
            row = json.loads(line, parse_float=Decimal)
            case, role = row["case"], row["actor"]
            assert row["binary_sha256"] == actors[case][role]["sha256"]
            duration = row["seconds"] * 10**9
            observations[case][role].append(round(duration) if stage.endswith("whole") else duration)
        assert set(observations) == set(cases)
        wins = []
        ties = []
        for case in cases:
            roles = observations[case]
            assert set(roles) == set("ABC") and all(len(values) == 24 for values in roles.values())
            previous, current, c = (median(roles[role]) for role in "ABC")
            ratios = float(previous / c), float(current / c)
            for label, ratio in zip(("previous_ratio", "new_ratio"), ratios):
                assert abs(reported["programs"][case][label] - ratio) < 1e-12
            estimates[case].append(ratios)
            if ratios[1] < 1:
                wins.append(case)
            elif ratios[1] == 1:
                ties.append(case)
        snapshots.append({"series": "original" if folder.parent == original else "fresh",
                          "sweep": folder.name, "wins": wins, "ties": ties})
    fields = ("previous_ratio", "new_ratio")
    pooled = {
        case: dict(zip(fields, map(geometric_mean, zip(*ratios))))
        for case, ratios in estimates.items()
    }
    aggregate = {field: geometric_mean(row[field] for row in pooled.values()) for field in fields}
    wins = [case for case in cases if pooled[case]["new_ratio"] < 1]
    assert result[stage] == {"aggregate": aggregate, "programs": pooled, "snapshots": snapshots, "wins": wins}
    print(stage, f"{len(wins)}/15", f"{aggregate['new_ratio']:.4f}×")
