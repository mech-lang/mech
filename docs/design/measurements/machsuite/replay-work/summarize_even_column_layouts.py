"""Exploratory estimate giving equal weight to each measured entry layout."""
from pathlib import Path
from random import Random
from statistics import median
import sys

from audit_shared_right_lane_products import observations
from recover_workers import read, write
from time_recovered_matrix import geomean

stem, *cases = sys.argv[1:]
if not cases:
    cases = ["backprop/" + size for size in ("small", "stock", "large")]
primary = Path(stem + "-matched")
main = observations(primary, read(primary / "plan.json"))
rng = Random(71954)
estimates = {}
for case in cases:
    size = case.rsplit("/", 1)[-1]
    folder = Path(stem + "-placement-" + case.replace("/", "-"))
    if not folder.is_dir():
        folder = Path(stem + "-placement-" + size)
    alt = observations(folder, read(folder / "plan.json"), placement=True)
    for lane in ("whole", "entry"):
        strata = (main[lane, case], alt[lane, 0x2e00], alt[lane, 0x2e80])
        series = [([row["A"] for row in stratum], [row["B"] for row in stratum])
                  for stratum in strata]
        assert all(len(before) == len(after) == 48 for before, after in series)
        point = geomean(median(before) / median(after) for before, after in series)
        samples = []
        for _ in range(10_000):
            paired = []
            for before, after in series:
                items = rng.choices(range(48), k=48)
                paired.append(median(before[i] for i in items) / median(after[i] for i in items))
            samples.append(geomean(paired))
        samples.sort()
        estimates[case + "/" + lane] = dict(ratio=point, ci95=[samples[250], samples[9749]])
write(Path(stem + "-layout-stratified.json"), estimates)
