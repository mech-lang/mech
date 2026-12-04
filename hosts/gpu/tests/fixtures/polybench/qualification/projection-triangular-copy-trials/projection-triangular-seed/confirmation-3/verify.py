#!/usr/bin/env python3
"""Reconstruct each recorded triple, numerical result and block-bootstrap interval without timing."""

import hashlib
import json
import math
import random
import runpy
import tarfile
from pathlib import Path


def digest(data):
    return hashlib.sha256(data).hexdigest()


def verify(root):
    metadata = json.loads((root / "files.json").read_bytes())
    assert all(
        digest((root / name).read_bytes()) == fingerprint
        for name, fingerprint in metadata.items()
    )
    plan = json.loads((root / "plan.json").read_bytes())
    assert plan["kind"] == "component"
    plan_hash = digest((root / "plan.json").read_bytes())
    protocol = runpy.run_path(str(root / "source/campaign.py"))
    verifier = runpy.run_path(str(root / "source/qualify-polybench-compact-call.py"))[
        "validation"
    ]
    correct = json.loads((root / "source/expected.json").read_bytes())
    with tarfile.open(root.parent / "actors.tar.xz") as binaries:
        for lane in ("whole", "entry"):
            for name, actors in plan["actors"][lane].items():
                for role, actor in actors.items():
                    assert (
                        digest(
                            binaries.extractfile(f"{name}/{lane}/{role}/worker").read()
                        )
                        == actor["sha256"]
                    )
    total = 0
    for stage, rules in plan["stages"].items():
        names = rules["scope"]
        lane = rules["lane"]
        folder = root / stage
        result = json.loads((folder / "result.json").read_bytes())
        samples = {n: {r: [] for r in "ABC"} for n in names}
        assert result["plan_sha256"] == plan_hash and result[
            "observations_sha256"
        ] == digest((folder / "observations.jsonl").read_bytes())
        log = iter(
            [
                json.loads(line)
                for line in (folder / "observations.jsonl").read_text().splitlines()
            ]
        )
        with tarfile.open(folder / "processes.tar.xz") as raw:
            for block in rules["schedule"]:
                for name in block["cases"]:
                    for role in block["order"]:
                        row = next(log)
                        assert (row["block"], row["case"], row["actor"]) == (
                            block["block"],
                            name,
                            role,
                        )
                        actor = plan["actors"][lane][name][role]
                        assert row["binary_sha256"] == actor["sha256"]
                        prefix = f"{block['block']:02}-{name}-{role}"
                        std = raw.extractfile(prefix + ".stdout").read()
                        assert (
                            digest(std) == row["stdout_sha256"]
                            and raw.extractfile(prefix + ".stderr").read() == b""
                        )
                        if lane != "whole" and role == "C":
                            data = json.loads(std.splitlines()[-1])
                            (seconds,) = data["samples_seconds"]
                            assert len(correct[name]) == len(data["values"]) and all(
                                math.isfinite(a)
                                and math.isclose(a, b, abs_tol=1e-9, rel_tol=1.0e-10)
                                for a, b in zip(data["values"], correct[name])
                            )
                        else:
                            rec = verifier(std.decode(), len(correct[name]), True)
                            seconds = rec["actual"].pop("seconds")
                            assert all(
                                all(x[k] == v for k, v in actor["expected"].items())
                                for x in rec.values()
                            )
                        assert (
                            row["seconds"] == seconds
                            and math.isfinite(seconds)
                            and seconds > 0
                        )
                        samples[name][role].append(seconds)
                        total += 1
        assert next(log, None) is None
        calculated = protocol["estimate"](
            samples, names, random.Random(rules["seed"] + 1), False
        )
        assert all(result[k] == v for k, v in calculated.items())
    print(
        f"Verified {total} process samples and all point estimates and stratified paired intervals."
    )


if __name__ == "__main__":
    verify(Path(__file__).resolve().parent)
