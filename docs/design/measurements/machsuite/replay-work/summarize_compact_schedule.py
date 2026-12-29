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
from expanded_matched_plan import measure, LAYOUTS
extra=measure(stem,True)
report = {}
random = Random(71954)
for size in ("small", "stock", "large"):
    case = "md-grid/" + size
    folder = Path(stem + "-placement-" + case.replace("/", "-"))
    alt = observations(folder, read(folder / "plan.json"), placement=True)
    for lane in ("whole", "entry"):
        strata = [main[lane, case], alt[lane, 0x2e00], alt[lane, 0x2e80], tight[lane, case]]
        assert all(len(stratum) == 48 for stratum in strata)
        strata=[list(stratum)+extra[case,lane,label] for stratum,label in zip(strata,LAYOUTS,strict=True)]
        assert all(len(z)==192 for z in strata)
        from collections import Counter
        assert all(sorted(Counter(''.join(row) for row in z).values())==[32]*6 for z in strata)
        samples = [{role: [row[role] for row in stratum] for role in "ABC"} for stratum in strata]
        ratios = {}
        for key, numerator, denominator in [
            ("baseline", "A", "C"), ("candidate", "B", "C"), ("speedup", "A", "B"),
        ]:
            point = geomean(median(row[numerator]) / median(row[denominator]) for row in samples)
            estimates = []
            for _ in range(10_000):
                resampled = []
                for row in samples:
                    draw = random.choices(range(192), k=192)
                    resampled.append(median(row[numerator][i] for i in draw) /
                                     median(row[denominator][i] for i in draw))
                estimates.append(geomean(resampled))
            estimates.sort()
            ratios[key] = dict(ratio=point, ci95=[estimates[250], estimates[9749]])
        effect = ratios["speedup"]
        report[case + "/" + lane] = {**effect, "layouts": 4, "blocks":192, "mech_c": {
            key: ratios[key] for key in ("baseline", "candidate")
        }}
        point, low, high = ((v - 1) * 100 for v in (effect["ratio"], *effect["ci95"]))
        a, b = (ratios[key]["ratio"] for key in ("baseline", "candidate"))
        upper = ratios["candidate"]["ci95"][1]
        print(f"{case}/{lane} {a:.3f} → {b:.3f}×, {point:+.2f}% "
              f"({low:+.2f}% to {high:+.2f}%), new upper {upper:.3f}×")
write(Path(stem + "-all-layouts.json"), report)
