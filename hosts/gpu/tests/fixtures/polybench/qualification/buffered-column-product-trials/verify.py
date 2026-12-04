#!/usr/bin/env python3
"""Verify the archived actors, raw process results and component statistics."""

from hashlib import file_digest
from math import prod, sqrt
from pathlib import Path
from random import Random
from statistics import median
import json
import runpy
import tarfile
import tempfile


def read(path):
    return json.loads(path.read_bytes())


def digest(path):
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


def candidate_ratio_interval(campaigns, lane, case, seed):
    phases = []
    for campaign in campaigns:
        records = [dict() for _ in range(24)]
        path = campaign / ("confirm-" + lane) / "observations.jsonl"
        for line in path.read_text().splitlines():
            row = json.loads(line)
            if row["case"] == case:
                records[row["block"]][row["actor"]] = row["seconds"]
        assert all(set(record) == set("ABC") for record in records)
        phases.append(records)

    def ratio(records):
        return median(row["B"] for row in records) / median(row["C"] for row in records)

    rng = Random(seed)
    values = []
    for _ in range(20000):
        ratios = [
            ratio([phase[i + rng.randrange(6)] for i in range(0, 24, 6) for _ in range(6)])
            for phase in phases
        ]
        values.append(sqrt(prod(ratios)) if len(phases) == 2 else prod(ratios) ** (1 / len(phases)))
    values.sort()
    return [values[499], values[19499]]


def verify(directory):
    with tempfile.TemporaryDirectory(prefix="polybench-streamed-column-") as tmp:
        root = Path(tmp)
        with tarfile.open(directory / "evidence.tar.gz") as archive:
            archive.extractall(root, filter="data")
        manifest = read(root / "files.json")
        assert all(digest(root / name) == expected for name, expected in manifest.items())

        for name in read(root / "trials.json"):
            trial = root / name
            pooled = read(trial / (name + "-pooled-confirmations.json"))
            baseline = read(trial / "full-scope.json")
            assert baseline["qualified_programs"] == 30
            assert baseline["changes_by_set"]["holdout"] == []
            recheck = tuple(trial / f"comparison-{i}" for i in range(1, len(pooled["whole"]["campaigns"]) + 1))
            for phase in recheck:
                runpy.run_path(str(phase / "verify.py"))["verify"](phase)
            for lane, record in pooled.items():
                for case, result in record["cases"].items():
                    if case == "geomean":
                        continue
                    candidate = candidate_ratio_interval(recheck, lane, case, f"{name}-{lane}-{case}")
                    assert result["candidate_to_c_interval95"] == candidate
            print("Verified", name)


if __name__ == "__main__":
    verify(Path(__file__).resolve().parent)
