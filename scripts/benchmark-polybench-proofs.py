#!/usr/bin/env python3
"""One fixed, randomized, position-balanced diagnostic for the proof audit."""
import argparse
import json
import math
from pathlib import Path
import random
import runpy
from statistics import geometric_mean, median

h = runpy.run_path(str(Path(__file__).with_name("qualify-polybench-proofs.py")))
ROOT, FIXTURE, check, read, write = (h[k] for k in ("ROOT", "FIXTURE", "check", "read", "write"))
validate = h["module"](ROOT / "scripts/qualify-polybench-compact-call.py").validation
BLOCKS = 12
SEED = 38373
LANES = ("entry", "whole")


def actors(frozen, candidate, controls, name, lane, previous=None):
    case = controls[name]
    pin = case["strict_kernel" if lane == "entry" else "control"]
    commands = {"C": ([Path(pin["path"]), "1" if lane == "entry" else "whole"],
                      pin["sha256"], case["calls"]["actual"])}
    refs = {}
    expected_bits = None
    studies = [(frozen, "published", ("enabled", "all")), (candidate, "branch", ("enabled",))]
    if previous is not None:
        studies.append((previous, "previous", ("enabled",)))
    for root, study, labels in studies:
        records = read(root / name / "receipt.json")
        if study == "published":
            gates = h["module"](ROOT / "scripts/polybench-proof-ablation.py").GATES
            check(records.keys() == {"enabled", "control", "all", *gates}, name)
        if expected_bits is None:
            expected_bits = records["enabled"]["original"]["calls"][lane]["liveout_sha256"]
        for key, forms in records.items():
            check(forms["original"]["worker"] == forms["decoded"]["worker"],
                  (name, key, "different decoded object or packet"))
            check(forms["original"]["calls"][lane]["liveout_sha256"] == expected_bits,
                  (name, key, "different output bits"))
        for label in labels:
            arm = "disabled" if label == "all" else study
            receipt = records[label]["original"]
            # An ablation that reproduces the exact same object and packet
            # shares the worker and observations. Never score identical code twice.
            if study == "published":
                if label == "all":
                    for key, variants in records.items():
                        if variants["original"]["worker"] == records["enabled"]["original"]["worker"]:
                            refs[key] = "published"
                        else:
                            check(variants["original"]["worker"] == receipt["worker"], (name, key))
                            refs[key] = "disabled"
                if label == "all" and refs["all"] == "published":
                    continue
            result = receipt["calls"][lane]
            check(result["shapes"] == case["calls"]["actual"]["shapes"], (name, arm))
            if study != "published":
                duplicate = next((key for key, (_, sha, _) in commands.items()
                                  if sha == result["worker_sha256"]), None)
                refs[study] = duplicate or study
                if duplicate:
                    continue
            commands[arm] = ([root / receipt["worker"] / lane] +
                             (["sample"] if lane == "entry" else ["whole", "sample"]),
                             result["worker_sha256"], result)
    for cmd, sha, _ in commands.values():
        check(h["digest"](cmd[0]) == sha, cmd)
    return commands, refs


def sample(actor, lane, pin, expected):
    cmd, _, receipt = pin
    out = h["run"](cmd, cmd[0].parent)
    if actor == "C" and lane == "entry":
        result = json.loads(out.splitlines()[-1])
        check(len(result["values"]) == len(expected)
              and all(math.isclose(a, b, abs_tol=1e-9, rel_tol=1e-10)
                      for a, b in zip(result["values"], expected)), "C output differs")
        seconds, = result["samples_seconds"]
    else:
        calls = validate(out, len(expected), True)
        for row in calls.values():
            check(all(row[k] == receipt[k] for k in ("status", "origin", "shapes", "cells",
                  "max_absolute_error", "liveout_sha256")), (actor, cmd, "changed output"))
        seconds = calls["actual"]["seconds"]
    check(0 < seconds < math.inf, cmd)
    return seconds


def summarize(records):
    rng = random.Random(SEED + 1)
    draws = [rng.choices(range(BLOCKS), k=BLOCKS) for _ in range(5000)]
    report = {}
    for lane in LANES:
        report[lane] = {}
        for name, record in records[lane].items():
            observations = record["observations"]
            def ratios(indices):
                totals = {k: median(v for i in indices for v in observations[i][k])
                          for k in observations[0]}
                return {k: total/totals["C"] for k, total in totals.items() if k != "C"}
            point = ratios(range(BLOCKS))
            samples = [ratios(draw) for draw in draws]
            intervals = {}
            for key in point:
                distribution = sorted(s[key] for s in samples)
                intervals[key] = [distribution[124], distribution[4875]]
            if "disabled" not in point:
                point["disabled"] = point["published"]
                intervals["disabled"] = intervals["published"]
            if "branch" not in point:
                alias = record["worker_refs"]["branch"]
                point["branch"] = point[alias]
                intervals["branch"] = intervals[alias]
            report[lane][name] = dict(ratios=point, intervals=intervals)
    for lane, rows in report.items():
        for arm in ("published", "disabled", "branch"):
            ratios = [row["ratios"][arm] for row in rows.values()]
            print(lane, arm, geometric_mean(ratios), sum(r < 1 for r in ratios),
                  sum(row["intervals"][arm][1] < 1 for row in rows.values()))
    return report


def benchmark(args):
    controls = read(args.controls / "index.json")
    check(controls["complete"] and not controls["calls_timed"], "unqualified C")
    cases = {case["name"]: case for case in read(ROOT / FIXTURE / "cases.json")["cases"]}
    check(len(cases) == 30 and cases.keys() == controls["cases"].keys(), "incomplete suite")
    workers, records = {}, {lane: {} for lane in LANES}
    for lane in LANES:
        for name in cases:
            commands, refs = actors(args.frozen, args.candidate, controls["cases"], name, lane,
                                    args.previous)
            workers[lane, name] = commands
            records[lane][name] = {"worker_sha256": {k: c[1] for k, c in commands.items()},
                                  "worker_refs": refs, "observations": [], "orders": []}
    args.out.mkdir(parents=True, exist_ok=False)
    write(args.out / "plan.json", {"seed": SEED, "blocks": BLOCKS, "cases": records})
    rng = random.Random(SEED)
    for block in range(BLOCKS):
        order = list(workers)
        rng.shuffle(order)
        for lane, name in order:
            commands = workers[lane, name]
            for cmd, sha, _ in commands.values():
                check(h["digest"](cmd[0]) == sha, cmd)
            group = {k: [] for k in commands}
            roles = list(commands)
            rng.shuffle(roles)
            rotations = [roles[i:] + roles[:i] for i in range(len(roles))]
            # Four to six observations per binary per block. Each binary
            # occupies each launch position equally often in every block.
            if len(roles) < 4:
                rotations.extend([r[::-1] for r in rotations])
            rng.shuffle(rotations)
            for rotation in rotations:
                for role in rotation:
                    group[role].append(sample(role, lane, commands[role], cases[name]["expected"]))
            records[lane][name]["observations"].append(group)
            records[lane][name]["orders"].append(rotations)
        write(args.out / "observations.json", records)
        print(block+1, "blocks complete", flush=True)
    write(args.out / "ratios.json", summarize(records))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("frozen", "candidate", "controls", "out"):
        parser.add_argument("--" + arg, type=Path, required=True)
    parser.add_argument("--previous", type=Path, help="include the previous worker when its hash differs")
    if not __debug__:
        parser.error("validation requires Python assertions")
    args = parser.parse_args()
    for key, path in vars(args).items():
        if path is not None:
            setattr(args, key, path.resolve())
    benchmark(args)
