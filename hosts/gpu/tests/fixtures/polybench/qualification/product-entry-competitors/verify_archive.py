"""Replay the archived point estimates, paired intervals and process output fingerprints."""
import json
import math
from pathlib import Path
import runpy
import tarfile

from phases import get_ticks, summarize
from study import ROOT, digest, read, sha


def compare_out(raw, receipt, count):
    found = validator(raw.decode(), count, True)
    assert all({k: call[k] for k in receipt} == receipt for call in found.values())
    return found["actual"]["seconds"]


def strict_out(raw, case):
    final = json.loads(raw.splitlines()[-1])
    assert len(final["values"]) == len(cells[case])
    assert all(math.isclose(a, b, abs_tol=1e-9, rel_tol=1e-10)
               for a, b in zip(final["values"], cells[case]))
    elapsed, = final["samples_seconds"]
    return elapsed


def extract(stream, name):
    item = stream.extractfile(name)
    assert item
    return item.read()


def verify_ordinary(mode, manifest):
    folder = ROOT / mode
    path = folder / "plan.json"
    spec = read(path)
    assert sha(path) == manifest["sha256"]
    for label, stage in spec["stages"].items():
        path = folder / label
        actors = spec["actors"][stage["lane"]]
        stored = read(path / "result.json")
        computed = runner["summarize"](path, stage, statistics, actors)
        computed["plan_sha256"] = manifest["sha256"]
        assert computed == stored, (mode, label)
        log = (path / "observations.jsonl").read_text().splitlines()
        with tarfile.open(path / "processes.tar.xz", "r:xz") as proc:
            assert len(log) * 2 == len(proc.getmembers())
            for line in log:
                row = json.loads(line)
                block, case, role = (row[k] for k in ("block", "case", "actor"))
                actor = actors[case][role]
                assert row["binary_sha256"] == actor["sha256"]
                prefix = f"{block:02}-{case}-{role}"
                raw = extract(proc, prefix + ".stdout")
                assert digest(raw) == row["stdout_sha256"]
                seconds = strict_out(raw, case) if role == "C" and stage["lane"] == "entry" else compare_out(
                    raw, actor["expected"], len(cells[case]))
                assert seconds == row["seconds"]
        print(mode, label, len(log), "process records")


def verify_phases(phase):
    for case, lanes in phase["cases"].items():
        for lane, config in lanes.items():
            path = ROOT / "phases" / case / lane
            observations = path / "observations.jsonl"
            rows = [json.loads(line) for line in observations.read_text().splitlines()]
            assert [r["roles"] for r in rows] == config["schedule"]
            assert [r["block"] for r in rows] == list(range(len(rows)))
            stored = read(path / "result.json")
            result = summarize(observations, config)
            assert result["observations"]["sha256"] == stored["observations"]["sha256"]
            result["observations"] = stored["observations"]
            assert result == stored
            with tarfile.open(path / "processes.tar.xz", "r:xz") as proc:
                assert len(rows) * 8 == len(proc.getmembers())
                for row in rows:
                    for role in row["roles"]:
                        actor = config["actors"][role]
                        event = row["phases_ns"][role]
                        assert event["worker_sha256"] == actor["sha256"]
                        assert math.isfinite(event["total"]) and event["total"] > 0
                        if role == "C":
                            continue
                        prefix = f"{row['block']:02d}-{role}"
                        stdout = extract(proc, prefix + ".stdout")
                        assert digest(stdout) == event["stdout_sha256"]
                        assert compare_out(stdout, actor["expected"], len(cells[case])) * 1e9 == event["total"]
                        if role.endswith("_marked"):
                            stderr = extract(proc, prefix + ".stderr")
                            assert all(event[key] == value for key, value in get_ticks(stderr).items())
            print(case, lane, len(rows), "phase blocks")


protocol = read(ROOT / "protocol.json")
source_pins = read(ROOT / "verified-actors.json")["sources"]
for key, filename in protocol.items():
    assert sha(ROOT / filename) == source_pins[key]["sha256"], key
validator = runpy.run_path(str(ROOT / protocol["validation"]))["validation"]
statistics = runpy.run_path(str(ROOT / protocol["statistics"]))
runner = runpy.run_path(str(ROOT / protocol["runner"]))
cells = {row["name"]: row["expected"] for row in read(ROOT / protocol["cases"])["cases"]}
freeze = read(ROOT / "freeze.json")
assert sha(ROOT / "study.py") == freeze["script"]["sha256"]
for mode, manifest in freeze["plans"].items():
    verify_ordinary(mode, manifest)
phase = read(ROOT / "phase-plan.json")
assert sha(ROOT / "verified-actors.json") == phase["audit"]["sha256"]
assert sha(ROOT / "study.py") == phase["helpers"]["sha256"]
assert sha(ROOT / "phases.py") == phase["script"]["sha256"]
verify_phases(phase)
