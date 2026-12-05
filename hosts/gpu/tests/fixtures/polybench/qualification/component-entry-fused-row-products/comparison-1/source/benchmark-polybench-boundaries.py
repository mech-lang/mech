#!/usr/bin/env python3
"""Measure complete calls and direct numerical entries for an already frozen PolyBench integration."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import random
import runpy
import subprocess

FIXTURE = Path("hosts/gpu/tests/fixtures/polybench")
KEYS = ("status", "origin", "shapes", "cells", "liveout_sha256", "max_absolute_error")
LANES = ("whole", "entry", "direct")
SETS = ("optimization", "holdout")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read(path):
    return json.loads(Path(path).read_text())


def write(path, record):
    with path.open("x") as stream:
        print(json.dumps(record, indent=2, allow_nan=False), file=stream)


def output(record):
    return {k: record[k] for k in KEYS}


def tools_for(repo, freeze):
    # Use the balanced schedule and estimator that produced the integration's original scores.
    return {
        "statistics": freeze.parent / "campaign.py",
        "validation": repo / "scripts/qualify-polybench-compact-call.py",
        "cases": repo / FIXTURE / "cases.json",
        "split": repo / FIXTURE / "optimization-protocol.json",
    }


def bind_mech(case, role, form, declared, frozen):
    obj = frozen["arms"][role]["cases"][case][form]
    require(declared["object_sha256"] == obj["object"]["sha256"], f"{case}/{role}/{form}: changed Object")
    bound = {}
    for lane in LANES:
        if lane == "entry":
            pin = obj["worker"]
            require(sha(pin["path"]) == pin["sha256"], f"{case}: compiled-entry worker changed")
            expected = output(obj["qualified"]["actual"])
            require(output(obj["qualified"]["warm"]) == expected, f"{case}: compiled-entry qualification differs")
            bound[lane] = {"argv": [pin["path"], "sample"], "sha256": pin["sha256"], "expected": expected}
            continue
        actor = declared.get("inner" if lane == "direct" else lane)
        if actor is None:
            require(lane == "direct", f"{case}: missing whole call")
            continue
        argv = actor["argv"]
        require(sha(argv[0]) == actor["sha256"], f"{case}: worker changed")
        expected = output(actor["actual"])
        require(output(actor["warm"]) == expected, f"{case}: warm and actual qualification differ")
        require(expected == output(obj["qualified"]["actual"]), f"{case}: result differs from qualified Object")
        bound[lane] = {"argv": argv, "sha256": actor["sha256"], "expected": expected}
    return bound


def make_plan(args):
    frozen = read(args.freeze)
    require(frozen["holdout_observations_before_freeze"] == 0, "expected integration's pre-holdout freeze")
    require(sha(args.freeze) == (args.freeze.parent / "frozen-sha256.txt").read_text().strip(), "invalid freeze")
    sources = tools_for(args.repo, args.freeze)
    protocol = runpy.run_path(str(sources["statistics"]))
    mech, c_index = read(args.mech), read(args.c)
    require(mech["schema"] == "mech.polybench.paired-boundary-actors.v1", "unknown worker index")
    require(c_index["schema"] == "mech.polybench.strict-c-complete-suite.v1" and c_index["complete"]
            and c_index["calls_timed"] == 0, "unqualified C suite")
    splits = {s: read(sources["split"])[s] for s in SETS}
    names = splits["optimization"] + splits["holdout"]
    require(len(names) == len(set(names)) == 30 and all(len(v) == 15 for v in splits.values()), "invalid split")
    c_pins = read(args.repo / FIXTURE / "baseline-m3-mini.json")["runs"]
    actors = {lane: {} for lane in LANES}
    require(set(c_index["cases"]) == set(names), "C suite differs from the fixed population")
    for role in ("A", "B"):
        require(mech["arms"][role]["driver"]["sha256"] == frozen["arms"][role]["compiler"]["sha256"],
                f"compiler {role} differs from freeze")
    for name in names:
        c = c_index["cases"][name]
        require(sha(c["qualification"]["path"]) == c["qualification"]["sha256"], f"{name}: C qualification changed")
        chosen = {}
        for role in ("A", "B"):
            bound = [bind_mech(name, role, form, mech["arms"][role]["cases"][name][form], frozen)
                     for form in ("original", "decoded")]
            require(bound[0].keys() == bound[1].keys(), f"{name}: inconsistent entry availability")
            chosen[role] = bound[0]
        for lane in LANES:
            key = "control" if lane == "whole" else "strict_kernel"
            if not all(lane in arm for arm in chosen.values()):
                continue
            pin = c[key]
            require(sha(pin["path"]) == pin["sha256"], f"{name}: C binary changed")
            if lane != "whole":
                require(pin["sha256"] == c_pins[name+"-mini"]["c_binary_sha256"], f"{name}: wrong strict kernel")
            require(all(arm[lane]["expected"]["shapes"] == c["calls"]["actual"]["shapes"]
                        and arm[lane]["expected"]["cells"] == c["calls"]["actual"]["cells"]
                        for arm in chosen.values()), f"{name}: C/Mech geometry differs")
            actors[lane][name] = {role: arm[lane] for role, arm in chosen.items()}
            actors[lane][name]["C"] = {"argv": [pin["path"], "whole" if lane == "whole" else "1"],
                                        "sha256": pin["sha256"], "expected": output(c["calls"]["actual"])}
    study = "polybench-call-boundaries/" + sha(args.freeze)
    stages = {}
    for group, members in splits.items():
        for lane in LANES:
            scope = [n for n in members if n in actors[lane]]
            stage = group + "-" + lane
            stages[stage] = {"scope": scope, "population": members, "lane": lane, "group": group,
                             "schedule": protocol["schedule"](study, stage, scope),
                             "seed": protocol["seed"](study, stage)}
    args.out.mkdir(parents=True, exist_ok=False)
    plan = {"schema": "mech.polybench.call-boundaries.v1", "commit": frozen["candidate_commit"],
            "freeze_sha256": sha(args.freeze), "tools": {k: sha(v) for k,v in sources.items()},
            "runner_sha256": sha(__file__), "qualified_inputs": {"mech": sha(args.mech), "c": sha(args.c)},
            "host": {"system": platform.system(), "release": platform.release(), "machine": platform.machine()},
            "boundaries": {
                "whole": "External inputs ready. Charge ordinary Mech binding, context, numerical work and reclamation; C uses its published in-place inputs and pays for private arrays, computation and release. Pause both clocks for live-out inspection.",
                "entry": "One complete compiled Mech entry after host setup. The heap context and input/output descriptors are ready. The timer includes numerical work and every allocation performed by that entry. Compare with the pinned C kernel after declared buffers are prepared.",
                "direct": "Mech direct-output entry with bound inputs and a caller-visible destination. Charge current geometry checks, compiler-selected scratch and all numerical work. C uses its published kernel with externally declared arrays ready.",
            },
            "actors": actors, "stages": stages}
    write(args.out / "plan.json", plan)
    print(sha(args.out / "plan.json"))


def check_plan(args):
    plan = read(args.out / "plan.json")
    require(sha(args.out / "plan.json") == args.plan_sha256, "plan differs from published fingerprint")
    require(sha(args.freeze) == plan["freeze_sha256"] and sha(__file__) == plan["runner_sha256"],
            "freeze or timing runner changed")
    sources = tools_for(args.repo, args.freeze)
    require(all(sha(p) == plan["tools"][k] for k,p in sources.items()), "protocol or fixture changed")
    return plan, sources


def summarize(folder, stage, protocol, actors):
    scope = stage["scope"]
    if not scope:
        return {"coverage": 0, "population": len(stage["population"]), "observations": 0}
    samples = {name: {role: [] for role in "ABC"} for name in scope}
    count = 0
    with (folder / "observations.jsonl").open() as log:
        for block in stage["schedule"]:
            for name in block["cases"]:
                for role in block["order"]:
                    row = json.loads(next(log))
                    require((row["case"], row["actor"], row["block"]) == (name, role, block["block"]), "wrong schedule")
                    require(row["binary_sha256"] == actors[name][role]["sha256"], "wrong timed actor")
                    require(math.isfinite(row["seconds"]) and row["seconds"] > 0, "invalid time")
                    samples[name][role].append(row["seconds"])
                    count += 1
        require(not log.readline(), "unexpected observations")
    result = protocol["estimate"](samples, scope, random.Random(stage["seed"]+1), stage["group"]=="holdout")
    if len(scope) != len(stage["population"]):
        # Never promote a subset geometric mean to a partition statistic.
        del result["aggregate"]
    result.update(coverage=len(scope), population=len(stage["population"]), observations=count,
                  observations_sha256=sha(folder / "observations.jsonl"))
    return result


def measure(args):
    plan, sources = check_plan(args)
    measure_stage(args, plan, sources)


def measure_stage(args, plan, sources):
    """Run or verify one already validated prospective stage."""
    protocol = runpy.run_path(str(sources["statistics"]))
    validate = runpy.run_path(str(sources["validation"]))["validation"]
    expected = {c["name"]: c["expected"] for c in read(sources["cases"])["cases"]}
    stage = plan["stages"][args.stage]
    actors = plan["actors"][stage["lane"]]
    env = {k:v for k,v in os.environ.items() if not k.startswith(("MECH_", "DYLD_", "LD_"))}
    folder = args.out / args.stage
    if args.action == "run":
        for name in stage["scope"]:
            for actor in actors[name].values():
                require(sha(actor["argv"][0]) == actor["sha256"], f"{name}: actor changed")
        folder.mkdir(exist_ok=False)
        with (folder / "observations.jsonl").open("x") as log:
            for block in stage["schedule"]:
                for name in block["cases"]:
                    for role in block["order"]:
                        actor = actors[name][role]
                        run = subprocess.run(actor["argv"], capture_output=True, timeout=180, env=env)
                        if getattr(args, "save_process_output", False):
                            prefix = f"{block['block']:02}-{name}-{role}"
                            (folder / (prefix + ".stdout")).write_bytes(run.stdout)
                            (folder / (prefix + ".stderr")).write_bytes(run.stderr)
                        if run.returncode:
                            (folder / "failed.stderr").write_bytes(run.stderr)
                            run.check_returncode()
                        if stage["lane"] != "whole" and role == "C":
                            result = json.loads(run.stdout.splitlines()[-1])
                            values = expected[name]
                            require(len(values) == len(result["values"]) and all(math.isclose(x,y,abs_tol=1e-9,rel_tol=1e-10)
                                    for x,y in zip(values,result["values"])), f"{name}: strict C output differs")
                            seconds, = result["samples_seconds"]
                        else:
                            calls = validate(run.stdout.decode(), len(expected[name]), True)
                            require(all(output(v) == actor["expected"] for v in calls.values()), f"{name}: output mismatch")
                            seconds = calls["actual"]["seconds"]
                        require(math.isfinite(seconds) and seconds > 0, "bad timer")
                        print(json.dumps({"case": name, "actor": role, "block": block["block"], "seconds": seconds,
                                          "load": os.getloadavg(), "binary_sha256": actor["sha256"],
                                          "stdout_sha256": hashlib.sha256(run.stdout).hexdigest()}), file=log, flush=True)
    result = summarize(folder, stage, protocol, actors)
    result["plan_sha256"] = args.plan_sha256
    if args.action == "run":
        write(folder / "result.json", result)
    else:
        require(read(folder / "result.json") == result, "estimate differs from archived observations")
    print(json.dumps({k:v for k,v in result.items() if k != "programs"}))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("plan","run","verify"))
    for name in ("repo","freeze","out"):
        parser.add_argument("--"+name, type=lambda x:Path(x).resolve(), required=True)
    parser.add_argument("--mech", type=Path)
    parser.add_argument("--c", type=Path)
    parser.add_argument("--plan-sha256")
    parser.add_argument("--stage", choices=[s+"-"+lane for s in SETS for lane in LANES])
    args = parser.parse_args()
    if args.action == "plan":
        if not args.mech or not args.c:
            parser.error("plan requires --mech and --c qualification indexes")
        make_plan(args)
    else:
        if not args.stage or not args.plan_sha256:
            parser.error("run and verify require --stage and --plan-sha256")
        measure(args)


if __name__ == "__main__":
    main()
