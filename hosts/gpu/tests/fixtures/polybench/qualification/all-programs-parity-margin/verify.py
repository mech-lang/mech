"""Recompute the matched PolyBench ratios from archived block observations."""
from collections import defaultdict
from hashlib import sha256
import json
from math import isclose, isfinite
from pathlib import Path
from statistics import geometric_mean, median
import sys
from tarfile import open as open_tar

root = Path(sys.argv[1]) if len(sys.argv) == 2 else Path(__file__).parent
for filename, expected in json.loads((root / "files.json").read_text()).items():
    assert sha256((root / filename).read_bytes()).hexdigest() == expected, filename
manifest = json.loads((root / "experiments.json").read_text())


def equal_number(observed, recorded):
    assert isclose(observed, recorded, rel_tol=1e-12), (observed, recorded)


with open_tar(root / "timing-receipts.tar.gz") as archive:
    for name, study in manifest["studies"].items():
        recorded = study["ratios"]
        series = defaultdict(list)
        for index in range(1, study["sweeps"] + 1):
            folder = f"{name}/sweep-{index:02}"
            raw_plan = archive.extractfile(f"{folder}/plan.json").read()
            plan = json.loads(raw_plan)
            assert plan["changed_objects"] == recorded["changed_objects"]
            for boundary in ("whole", "entry"):
                artifacts = plan["actors"][boundary]
                if name == "initial-identical-workers":
                    assert all(actors["A"]["sha256"] == actors["B"]["sha256"] for actors in artifacts.values())
                lane = plan["stages"][boundary]
                raw = archive.extractfile(f"{folder}/{boundary}/observations.jsonl").read()
                receipt = json.load(archive.extractfile(f"{folder}/{boundary}/result.json"))
                assert receipt["plan_sha256"] == sha256(raw_plan).hexdigest()
                assert receipt["observations_sha256"] == sha256(raw).hexdigest()
                samples = defaultdict(lambda: defaultdict(list))
                observations = [json.loads(line) for line in raw.splitlines()]
                schedule = [(case, actor, row["block"]) for row in lane["schedule"]
                            for case in row["cases"] for actor in row["order"]]
                assert [(o["case"], o["actor"], o["block"]) for o in observations] == schedule
                assert len(observations) == receipt["observations"] == 72 * len(lane["scope"])
                for observation in observations:
                    case, actor = observation["case"], observation["actor"]
                    assert observation["binary_sha256"] == artifacts[case][actor]["sha256"]
                    seconds = observation["seconds"]
                    assert isfinite(seconds) and seconds > 0
                    samples[case][actor].append(seconds)
                assert set(samples) == set(lane["scope"])
                ratios = {}
                for case, actors in samples.items():
                    assert all(len(actors[role]) == 24 for role in "ABC")
                    a, b, c = (median(actors[role]) for role in "ABC")
                    ratios[case] = (a / c, b / c)
                    for i, ratio in enumerate(ratios[case]):
                        equal_number(ratio, recorded["cases"][boundary]["sweeps"][index-1][case][i])
                for i, field in enumerate(("previous_ratio", "new_ratio")):
                    equal_number(
                        geometric_mean(pair[i] for pair in ratios.values()), receipt["aggregate"][field]
                    )
                series[boundary].append(ratios)

        for boundary, sweeps in series.items():
            verified = recorded["cases"][boundary]
            for i in range(2):
                values = {
                    case: geometric_mean(sweep[case][i] for sweep in sweeps)
                    for case in sweeps[0]
                }
                for case, ratio in values.items():
                    equal_number(ratio, verified["programs"][case][i])
                equal_number(geometric_mean(values.values()), verified["aggregate"][i])
                assert sum(ratio < 1 for ratio in values.values()) == verified["wins"][i]
        print(f"{name} verified on both timing boundaries")
