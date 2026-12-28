"""Verify the compiled-entry recheck from the archived actors and process outputs."""
import argparse
import hashlib
import json
import math
from math import prod
from pathlib import Path
from random import Random
from runpy import run_path
from statistics import median
import tarfile

HERE = Path(__file__).resolve().parent
PARENT_REPORT = "complete-and-inner-entry-packed-product-terminal"

def read(path):
    return json.loads(path.read_bytes())

def hash_bytes(data):
    return hashlib.sha256(data).hexdigest()

def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def geo(values):
    data = list(values)
    return prod(data) ** (1 / len(data))

def ratio(rows):
    return median(row[arm] for row in rows for arm in "AB") / median(row["C"] for row in rows)

def verify_reference(path, plan):
    assert sha(path / "plan.json") == plan["reference"]["sha256"]
    earlier = read(path / "plan.json")
    expected_hashes = set()
    for name, actors in plan["actors"]["entry"].items():
        original = earlier["actors"]["entry"][name]
        assert actors["A"] == actors["B"] == original["B"]
        assert actors["C"] == original["C"]
        expected_hashes.update(actors[role]["sha256"] for role in "ABC")
    found = set()
    with tarfile.open(path / "actors.tar.gz", "r|gz") as archive:
        for record in archive:
            fingerprint = record.name.removeprefix("by-sha256/")
            if fingerprint in expected_hashes:
                assert record.isfile() and fingerprint not in found
                assert hash_bytes(archive.extractfile(record).read()) == fingerprint
                found.add(fingerprint)
    assert found == expected_hashes

def verify_stage(name, stage, actors, expected, validate, fingerprint):
    folder = HERE / name
    report = read(folder / "result.json")
    records = folder / "observations.jsonl"
    raw = folder / "processes.tar.gz"
    assert sha(records) == report["observations_sha256"]
    assert fingerprint == report["plan_sha256"]
    manifests = read(folder / "process-archive.json")
    assert sha(raw) == manifests["sha256"]
    observations = [json.loads(line) for line in records.read_text().splitlines()]
    assert len(observations) == report["observations"] == 24 * 3 * 15
    scope = stage["scope"]
    rows = {case: [dict() for _ in range(24)] for case in scope}
    order = [(block["block"], case, role) for block in stage["schedule"]
             for case in block["cases"] for role in block["order"]]
    fields = ("status", "origin", "shapes", "cells", "liveout_sha256", "max_absolute_error")
    streams = {}
    with tarfile.open(raw, "r|gz") as archive:
        for member in archive:
            assert member.isfile() and member.name not in streams
            streams[member.name] = archive.extractfile(member).read()
    assert len(streams) == manifests["streams"] == 2 * len(observations)
    for (block, case, role), record in zip(order, observations, strict=True):
        assert (block, case, role) == (record["block"], record["case"], record["actor"])
        actor = actors[case][role]
        prefix = f"{block:02}-{case}-{role}"
        stdout = streams.pop(prefix + ".stdout")
        assert hash_bytes(stdout) == record["stdout_sha256"]
        assert record["binary_sha256"] == actor["sha256"]
        assert streams.pop(prefix + ".stderr") == b""
        if role == "C":
            data = json.loads(stdout.splitlines()[-1])
            assert len(data["values"]) == len(expected[case])
            assert all(math.isclose(a, b, abs_tol=1e-9, rel_tol=1e-10)
                       for a, b in zip(data["values"], expected[case]))
            seconds, = data["samples_seconds"]
        else:
            calls = validate(stdout.decode(), len(expected[case]), True)
            for call in calls.values():
                assert {key: call[key] for key in fields} == actor["expected"]
            seconds = calls["actual"]["seconds"]
        assert seconds == record["seconds"] > 0
        assert role not in rows[case][block]
        rows[case][block][role] = record["seconds"]
    assert not streams
    assert all(set(block) == set("ABC") for single in rows.values() for block in single)
    return rows

def verify():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, default=HERE.parent / PARENT_REPORT)
    args = parser.parse_args()
    files = read(HERE / "files.json")
    assert {str(p.relative_to(HERE)) for p in HERE.rglob("*") if p.is_file()
            and p.name != "files.json" and "__pycache__" not in p.parts} == set(files)
    assert all(sha(HERE / path) == digest for path, digest in files.items())
    fingerprint = sha(HERE / "plan.json")
    assert fingerprint == (HERE / "plan.sha256").read_text().strip()
    plan = read(HERE / "plan.json")
    verify_reference(args.reference, plan)
    validation_file = args.reference / "source/qualify-polybench-compact-call.py"
    assert sha(validation_file) == plan["sources"]["validation"]["sha256"]
    validate = run_path(str(validation_file))["validation"]
    expected = read(args.reference / "source/expected.json")
    stages = plan["stages"]
    actors = plan["actors"]["entry"]
    assert len(stages) == 4 and len(actors) == 15
    rows = []
    for name, stage in stages.items():
        assert stage["scope"] == stage["population"] and set(stage["scope"]) == set(actors)
        assert stage["group"] == "optimization" and stage["lane"] == "entry"
        rows.append(verify_stage(name, stage, actors, expected, validate, fingerprint))

    pooled = {}
    for case in actors:
        repeats = [stage[case] for stage in rows]
        points = [ratio(repeat) for repeat in repeats]
        random = Random("pooled compiled entry A/A " + case + " " + fingerprint)
        draws = sorted(geo(ratio([repeat[start + random.randrange(6)]
                                  for start in range(0, 24, 6) for _ in range(6)])
                           for repeat in repeats) for _ in range(20000))
        pooled[case] = {"ratio": geo(points), "repeat_ratios": points,
                        "interval95": [draws[499], draws[19499]]}

    actual = read(HERE / "pooled.json")
    assert actual["programs"] == pooled and actual["source_sha256"] == fingerprint
    assert actual["geomean"] == geo(row["ratio"] for row in pooled.values())
    assert actual["below_C"] == sum(row["ratio"] < 1 for row in pooled.values())
    assert actual["interval_below_C"] == sum(row["interval95"][1] < 1 for row in pooled.values())
    print(f"Verified {len(rows) * 24 * 15 * 3:,} calls and actor fingerprints. "
          f"{actual['below_C']}/15 pooled below C and {actual['interval_below_C']}/15 intervals below C.")

if __name__ == "__main__":
    verify()
