"""Verify the archived files and recompute all matched timing and executed-work evidence."""
import hashlib
import json
from math import isclose, prod
from pathlib import Path
from random import Random
from statistics import median
import subprocess
import sys

root = Path(__file__).resolve().parent


def read(path):
    return json.loads(path.read_bytes())


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


manifest = read(root / "files.json")
assert set(manifest) == {p.relative_to(root).as_posix() for p in root.rglob("*")
                         if p.is_file() and p != root / "files.json"}
assert all(sha(root / name) == expected for name, expected in manifest.items())

def check_pool(source):
    published = read(source / "four-confirmations.json")
    for lane, group in published.items():
        samples = []
        points = []
        assert len(group["campaigns"]) == len(group["observation_sha256"]) == 4
        for i, expected in enumerate(group["observation_sha256"], 1):
            path = source / f"confirmation-{i}" / f"confirm-{lane}" / "observations.jsonl"
            assert sha(path) == expected
            blocks = [{} for _ in range(24)]
            for line in path.read_text().splitlines():
                event = json.loads(line)
                assert event["case"] == "gramschmidt"
                blocks[event["block"]][event["actor"]] = event["seconds"]
            assert all(set(row) == set("ABC") for row in blocks)
            points.append({r: median(row[r] for row in blocks) for r in "ABC"})
            samples.append(blocks)

        rng = Random(f"admitted-projection-operand-lowering:{lane}:gramschmidt")
        def draw():
            ratios = []
            for blocks in samples:
                rows = [blocks[base + rng.randrange(6)] for base in range(0, 24, 6) for _ in range(6)]
                ratios.append(median(r["A"] for r in rows) / median(r["B"] for r in rows))
            return prod(ratios) ** 0.25

        interval = sorted(draw() for _ in range(20000))
        previous = prod(row["A"] / row["C"] for row in points) ** 0.25
        current = prod(row["B"] / row["C"] for row in points) ** 0.25
        row = group["cases"]["gramschmidt"]
        assert isclose(row["previous_ratio"], previous)
        assert isclose(row["new_ratio"], current)
        assert isclose(row["speedup_percent"], 100 * (previous / current - 1))
        assert row["interval95_percent"] == [100 * (interval[i] - 1) for i in (499, 19499)]


reports = read(root / "physical-work.json")
for role, forms in reports.items():
    for form, result in forms.items():
        path = root / "reach" / role / form / "counts.json"
        trace = read(path)
        assert sha(path) == result["trace_sha256"]
        assert trace["object_sha256"] == result["object_sha256"]
        assert trace["full_output_sha256"] == result["liveout_sha256"]
        assert trace["both_calls_match_uninstrumented_stdout"]

for i in range(1, 5):
    subprocess.run([sys.executable, root / f"confirmation-{i}" / "verify.py"], check=True)
check_pool(root)
print("Verified all four matched confirmations and counted native work.")
