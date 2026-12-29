"""Use every preplanned layout with every paired observation within it."""
import json
from pathlib import Path
from random import Random
from statistics import median
import sys

from audit_shared_right_lane_products import observations
from recover_workers import digest, read, write
from time_recovered_matrix import geomean

[stem] = sys.argv[1:]
primary = Path(stem + "-matched")
aligned = Path(stem + "-aligned-arithmetic")
main = observations(primary, read(primary / "plan.json"))
tight = {}
plan = read(aligned / "plan.json")
measured = read(aligned / "results.json")
observations_path = aligned / "observations.jsonl"
assert measured["plan_sha256"] == digest(aligned / "plan.json")
assert measured["observation_sha256"] == digest(observations_path)
rows = [json.loads(line) for line in observations_path.read_text().splitlines()]
expected = [(i, lane, case, order) for i, block in enumerate(plan["schedule"])
            for lane, case, order in block]
assert [(r["block"], r["lane"], r["case"], r["order"]) for r in rows] == expected
for row in rows:
    tight.setdefault((row["lane"], row["case"]), []).append(row["time_ns"])
report = {}
random = Random(71954)
for size in ("small", "stock", "large"):
    case = "stencil3d/" + size
    folder = Path(stem + "-placement-" + case.replace("/", "-"))
    alt = observations(folder, read(folder / "plan.json"), placement=True)
    for lane in ("whole", "entry"):
        strata = [main[lane, case], alt[lane, 0x2e00], alt[lane, 0x2e80], tight[lane, case]]
        pairs = [([row["A"] for row in stratum], [row["B"] for row in stratum])
                 for stratum in strata]
        assert all(len(a) == len(b) == 48 for a, b in pairs)
        speedup = geomean(median(a) / median(b) for a, b in pairs)
        estimates = []
        for _ in range(10_000):
            resampled = []
            for a, b in pairs:
                draw = random.choices(range(48), k=48)
                resampled.append(median(a[i] for i in draw) / median(b[i] for i in draw))
            estimates.append(geomean(resampled))
        estimates.sort()
        limits = estimates[250], estimates[9749]
        report[case + "/" + lane] = dict(ratio=speedup, ci95=limits, layouts=4)
        point, low, high = ((v-1)*100 for v in (speedup, *limits))
        print(f"{case}/{lane} {point:+.2f}% ({low:+.2f}% to {high:+.2f}%)")
write(Path(stem + "-all-layouts.json"), report)
