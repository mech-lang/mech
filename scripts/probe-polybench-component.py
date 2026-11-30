#!/usr/bin/env python3
"""Freeze, execute and analyze the one named typed-F64 component campaign."""
import argparse
import datetime
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import platform
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "hosts/gpu/tests/fixtures/polybench"
sys.path.insert(0, str(Path(__file__).parent))
import polybench_component as component


def read(path):
    return json.loads(Path(path).read_text())


def write_new(path, value):
    with Path(path).open("x") as output:
        output.write(json.dumps(value, indent=2, allow_nan=False) + "\n")


def write_progress(path, value):
    # Only the fixed campaign's progress receipt is updated; raw files are exclusive.
    Path(path).write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")


def utc():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()


def fingerprint(root):
    names = subprocess.check_output(["git", "ls-files", "-co", "--exclude-standard"], cwd=root, text=True).splitlines()
    files = {name: component.digest(Path(root, name)) for name in sorted(set(names))
             if Path(name).suffix in (".rs", ".toml") or Path(name).name == "Cargo.lock"}
    return hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()


def sources():
    protocol = read(FIXTURE / "optimization-protocol.json")
    cases = {case["name"]: case for case in read(FIXTURE / "cases.json")["cases"]}
    for name in protocol["optimization"]:
        if component.digest(FIXTURE / (name + ".mec")) != cases[name]["mech_sha256"]:
            raise ValueError("benchmark source changed")
    return protocol, cases


def identities(plan):
    if fingerprint(plan["worktree"]) != plan["compiler_fingerprint"]:
        raise ValueError("research compiler source changed")
    for row in plan["actors"].values():
        if component.digest(row["driver"]) != row["driver_sha256"]:
            raise ValueError("actor executable changed")
    for row in plan["pinned_files"].values():
        if component.digest(row["path"]) != row["sha256"]:
            raise ValueError("campaign protocol or qualification changed")
    current = {key: value for key, value in os.environ.items()
               if key.startswith("MECH_") and key != "MECH_NATIVE_GENERATOR_F64_HOMES"}
    if current != plan["other_mech_environment"]:
        raise ValueError("native environment changed")


def freeze(args):
    public_plan = FIXTURE / "training-experiments/typed-f64-residence-component-plan.json"
    if public_plan.exists() or any(entry.get("campaign_id") == component.CAMPAIGN_ID
                                  for entry in read(FIXTURE / "component-retention-ledger.json")["entries"]):
        raise ValueError("the named component campaign has already been frozen or recorded")
    protocol, _ = sources()
    q = read(args.qualification)
    required = ["passed", "source_unchanged", "baseline_native_parity", "affected_domain_certified",
                "default_explicit_typed_equivalence", "full_recurrence_physical_gate", "maintained_qualification_passed"]
    if any(q.get(key) is not True for key in required):
        raise ValueError("component qualification is incomplete")
    spec = importlib.util.spec_from_file_location("benchmark", ROOT / "scripts/benchmark-polybench.py")
    benchmark = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(benchmark)
    incumbent = benchmark.incumbent_snapshot(args.accepted_driver)
    if incumbent["history_index"] != 70:
        raise ValueError("named exception starts at accepted70")
    policy_path = FIXTURE / "component-retention-policy-v1.json"
    policy = read(policy_path)
    if q["domain"]["affected"] + q["domain"]["unaffected"] == []:
        raise ValueError("source-derived domain not established")
    common = {"driver": q["driver"], "driver_sha256": q["driver_sha256"],
              "runtime_library_identities": q["runtime_library_identities"]}
    pinned = {"qualification": args.qualification, "statistics": Path(component.__file__),
              "runner": Path(__file__), "component_policy": policy_path,
              "target_policy": FIXTURE / "optimization-target-policy-v10.json",
              "protocol": FIXTURE / "optimization-protocol.json", "cases": FIXTURE / "cases.json"}
    plan = {"schema": "mech.polybench.component-campaign-plan.v1", "campaign_id": component.CAMPAIGN_ID,
            "created_at": utc(), "worktree": str(args.worktree.resolve()),
            "compiler_fingerprint": q["compiler_fingerprint"], "cases": protocol["optimization"],
            "domain": q["domain"], "schedule": component.schedule(protocol["optimization"]),
            "uncertainty": policy["uncertainty"], "actors": {
                "A": {"driver": str(args.accepted_driver.resolve()), "driver_sha256": incumbent["driver_sha256"],
                      "compiler_fingerprint": incumbent["compiler_fingerprint"], "setting": None},
                "B": {**common, "setting": "0"}, "C": {**common, "setting": None}},
            "pinned_files": {key: {"path": str(Path(path).resolve()), "sha256": component.digest(path)}
                             for key, path in pinned.items()},
            "other_mech_environment": {key: value for key, value in os.environ.items()
                                       if key.startswith("MECH_") and key != "MECH_NATIVE_GENERATOR_F64_HOMES"},
            "machine": {"platform": platform.platform(), "processor": platform.machine()},
            "performance_observations": 0, "holdout_observations": 0,
            "campaign_output": str(args.campaign_output.resolve()),
            "extension_or_result_based_retry": False, "ordinary_probe_after_campaign": False}
    identities(plan)
    write_new(args.output, plan)
    if args.output.resolve() != public_plan.resolve():
        write_new(public_plan, plan)
    print(args.output)


def run(args):
    if not args.no_owned_jobs:
        raise ValueError("component timing requires all owned builds/tests/profiles to be terminal")
    plan = read(args.plan)
    public_plan = FIXTURE / "training-experiments/typed-f64-residence-component-plan.json"
    if component.digest(public_plan) != component.digest(args.plan):
        raise ValueError("campaign differs from its single public preregistration")
    identities(plan)
    protocol, cases = sources()
    if plan["cases"] != protocol["optimization"] or plan["schedule"] != component.schedule(plan["cases"]):
        raise ValueError("component schedule or split changed")
    if args.output.resolve() != Path(plan["campaign_output"]):
        raise ValueError("campaign output differs from its preregistration")
    if args.output.exists():
        raise ValueError("a campaign cannot be overwritten, extended or retried")
    directory = args.output.with_suffix("")
    directory.mkdir(exist_ok=False)
    q = read(plan["pinned_files"]["qualification"]["path"])
    for name in plan["cases"]:
        write_new(directory / (name + "-inputs.json"), cases[name]["inputs"])
    receipt = {"schema": "mech.polybench.component-campaign.v1", "created_at": utc(),
               "campaign_id": component.CAMPAIGN_ID, "plan_sha256": component.digest(args.plan),
               "complete": False, "observations": [], "holdout_observations": 0}
    write_new(args.output, receipt)
    for scheduled in plan["schedule"]:
        # Integrity work runs between complete balanced blocks, never only
        # before one actor. Keep host/cache preparation independent of actor.
        if scheduled["sequence"] and scheduled["sequence"] % 45 == 0:
            identities(plan)
        actor = plan["actors"][scheduled["actor"]]
        env = os.environ.copy()
        env.pop("MECH_NATIVE_GENERATOR_F64_HOMES", None)
        if actor["setting"] is not None:
            env["MECH_NATIVE_GENERATOR_F64_HOMES"] = actor["setting"]
        name = scheduled["case"]
        argv = [actor["driver"], str(FIXTURE / (name + ".mec")),
                str(directory / (name + "-inputs.json")), "1"]
        prefix = directory / (f'{scheduled["sequence"]:03d}-{name}-{scheduled["actor"]}')
        stdout, stderr = Path(str(prefix) + ".stdout"), Path(str(prefix) + ".stderr")
        with stdout.open("x") as out, stderr.open("x") as err:
            child = subprocess.Popen(argv, cwd=plan["worktree"], env=env, stdout=out, stderr=err)
            try:
                code = child.wait(timeout=180)
            except BaseException:
                child.kill()
                child.wait()
                raise
        if code:
            raise RuntimeError("component actor failed; raw process files retained")
        raw = json.loads(stdout.read_text().strip().splitlines()[-1])
        expected = cases[name]["expected"]
        if (raw.get("status") != "ok" or len(raw["values"]) != len(expected)
                or any(not math.isfinite(x) or not math.isclose(x, y, rel_tol=1e-10, abs_tol=1e-9)
                       for x, y in zip(raw["values"], expected))
                or raw["report"] != q["execution_reports"][name]):
            raise ValueError("component values or source accounting differ")
        seconds, = raw["samples_seconds"]
        if not math.isfinite(seconds) or seconds <= 0:
            raise ValueError("invalid observation; no replacement allowed")
        receipt["observations"].append({**scheduled, "seconds": seconds, "pid": child.pid,
                                       "command": argv, "setting": actor["setting"], "exit_code": code,
                                       "execution_report": raw["report"],
                                       "stdout_path": str(stdout), "stderr_path": str(stderr),
                                       "stdout_sha256": component.digest(stdout), "stderr_sha256": component.digest(stderr)})
        write_progress(args.output, receipt)
        if len(receipt["observations"]) % 45 == 0:
            print("retained", len(receipt["observations"]), "of 810 observations", flush=True)
    identities(plan)
    component.samples(plan, receipt["observations"])
    receipt["complete"] = True
    receipt["source_unchanged"] = True
    receipt["finished_at"] = utc()
    write_progress(args.output, receipt)
    print("Fixed component campaign complete; 810 retained observations", flush=True)


def analyze(args):
    plan, campaign = read(args.plan), read(args.campaign)
    identities(plan)
    if not campaign["complete"] or campaign["plan_sha256"] != component.digest(args.plan):
        raise ValueError("campaign incomplete or plan changed")
    result = component.analyze(plan, campaign["observations"])
    pinned = {**plan["pinned_files"], "plan": {"path": str(args.plan.resolve()), "sha256": component.digest(args.plan)},
              "campaign": {"path": str(args.campaign.resolve()), "sha256": component.digest(args.campaign)}}
    write_new(args.output, {"schema": "mech.polybench.component-selection.v1", "created_at": utc(),
                           "campaign_id": component.CAMPAIGN_ID, "compiler_fingerprint": plan["compiler_fingerprint"],
                           "driver_sha256": plan["actors"]["C"]["driver_sha256"],
                           "selected_for_formal": result["selected_for_formal"],
                           "component_retained": result["component_retained"],
                           "statistics": result, "pinned_files": pinned,
                           "formal_observations": 0, "production_promoted": False})
    print(json.dumps({"groups": result["groups"], "classification": result["classification"],
                      "component_retained": result["component_retained"], "integration": result["integration"]}, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="command", required=True)
    freeze_parser = modes.add_parser("freeze")
    freeze_parser.add_argument("--worktree", type=Path, required=True)
    freeze_parser.add_argument("--qualification", type=Path, required=True)
    freeze_parser.add_argument("--accepted-driver", type=Path, required=True)
    freeze_parser.add_argument("--campaign-output", type=Path, required=True)
    freeze_parser.add_argument("--output", type=Path, required=True)
    freeze_parser.set_defaults(action=freeze)
    runner = modes.add_parser("run")
    runner.add_argument("--plan", type=Path, required=True)
    runner.add_argument("--output", type=Path, required=True)
    runner.add_argument("--no-owned-jobs", action="store_true")
    runner.set_defaults(action=run)
    analyzer = modes.add_parser("analyze")
    analyzer.add_argument("--plan", type=Path, required=True)
    analyzer.add_argument("--campaign", type=Path, required=True)
    analyzer.add_argument("--output", type=Path, required=True)
    analyzer.set_defaults(action=analyze)
    args = parser.parse_args()
    args.action(args)


if __name__ == "__main__":
    main()
