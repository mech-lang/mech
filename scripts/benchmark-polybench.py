#!/usr/bin/env python3
"""Freeze a compiler candidate, measure the fixed split, and append aggregate history.

The Rust checked-call driver and C adapters retain their original timing/cache
boundaries. Run actors sequentially; never run this alongside builds or profiles.
"""
import argparse
import datetime
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import platform
import statistics
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "hosts/gpu/tests/fixtures/polybench"
CONTROL_MODULE = Path(__file__).with_name("polybench_confirmation.py")
CONTROL_SPEC = importlib.util.spec_from_file_location("polybench_confirmation", CONTROL_MODULE)
CONTROLS = importlib.util.module_from_spec(CONTROL_SPEC)
CONTROL_SPEC.loader.exec_module(CONTROLS)
CONFIRMATION_PROTOCOL = FIXTURE / "optimization-confirmation-v1.json"
SELECTION_POLICY = FIXTURE / "performance-selection-policy-v5.json"
REPORTING_PROTOCOL = FIXTURE / "fresh-baseline-reporting-v1.json"
FRESH_SCHEMA = "mech.polybench.frozen-candidate.v3"


def incumbent_snapshot(driver):
    history_path = FIXTURE / "performance-history.json"
    history = read(history_path)
    ledger = read(FIXTURE / "performance-acceptance.json")
    if ledger["history_sha256"] != digest(history_path):
        raise ValueError("accepted-control ledger is stale")
    index = ledger["accepted_history_index"]
    candidate = history["entries"][index]["candidate"]
    if digest(driver) != candidate["driver_sha256"]:
        raise ValueError("incumbent executable is not the current accepted driver")
    return {"history_index": index, **{key: candidate[key] for key in (
        "label", "compiler_fingerprint", "driver_sha256")}}


def control_freeze_fields(driver, working_baseline=None):
    incumbent = ({"label": working_baseline, "driver_sha256": digest(driver)}
                 if working_baseline else incumbent_snapshot(driver))
    return {"incumbent": incumbent,
            "control_module_sha256": digest(CONTROL_MODULE),
            "confirmation_protocol_sha256": digest(CONFIRMATION_PROTOCOL),
            "selection_policy_sha256": digest(SELECTION_POLICY)}


def read(path):
    return json.loads(Path(path).read_text())


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def write(path, value):
    Path(path).write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")


def utc():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()


def command(args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def compiler_fingerprint(root=None):
    if root is None:
        root = ROOT
        paths = command(["git", "ls-files", "-co", "--exclude-standard"]).splitlines()
    else:
        root = Path(root)
        paths = subprocess.check_output(
            ["git", "ls-files", "-co", "--exclude-standard"], cwd=root, text=True).splitlines()
    files = {
        name: digest(root / name)
        for name in sorted(set(paths))
        if Path(name).suffix in (".rs", ".toml") or Path(name).name == "Cargo.lock"
    }
    return hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()


def protocol():
    spec = read(FIXTURE / "optimization-protocol.json")
    cases = {case["name"]: case for case in read(FIXTURE / "cases.json")["cases"]}
    optimize, holdout = spec["optimization"], spec["holdout"]
    assert len(set(optimize)) == len(optimize) == 15
    assert len(set(holdout)) == len(holdout) == 15
    assert not set(optimize) & set(holdout)
    assert set(optimize + holdout) == set(cases)
    for name, case in cases.items():
        assert digest(FIXTURE / f"{name}.mec") == case["mech_sha256"], name
    return spec, cases


def freeze(args):
    protocol()
    if args.output.exists():
        raise ValueError("a frozen candidate cannot be overwritten")
    incumbent_driver = getattr(args, "incumbent_driver", None)
    if incumbent_driver is None or args.reference_driver is None:
        raise ValueError("future formal freezes require incumbent and original reference drivers")
    report_only = getattr(args, "report_only", False)
    working_baseline = getattr(args, "working_baseline_label", None)
    if working_baseline and not report_only:
        raise ValueError("a working baseline requires a report-only freeze")
    control_fields = control_freeze_fields(incumbent_driver, working_baseline)
    component_fields = {}
    component_receipt = getattr(args, "component_selection_receipt", None)
    compiler_worktree = getattr(args, "compiler_worktree", None)
    if compiler_worktree is not None and component_receipt is None:
        raise ValueError("a separate compiler worktree requires its verified component-selection receipt")
    fingerprint = compiler_fingerprint(compiler_worktree) if compiler_worktree is not None else compiler_fingerprint()
    if compiler_worktree is not None:
        component_fields["compiler_worktree"] = str(compiler_worktree.resolve())
    if component_receipt is not None:
        if "MECH_NATIVE_GENERATOR_F64_HOMES" in os.environ:
            raise ValueError("component formal candidate uses the normal absent-setting Typed default")
        component_spec = importlib.util.spec_from_file_location(
            "polybench_component", Path(__file__).with_name("polybench_component.py"))
        component = importlib.util.module_from_spec(component_spec)
        component_spec.loader.exec_module(component)
        component_fields["component_selection"] = component.verify_selection(
            component_receipt, fingerprint, digest(args.driver),
            control_fields["incumbent"]["driver_sha256"], FIXTURE)
    write(args.output, {
        "schema": FRESH_SCHEMA,
        "reporting_protocol_sha256": digest(REPORTING_PROTOCOL),
        "report_only": report_only,
        "working_baseline_label": working_baseline,
        **control_fields,
        **component_fields,
        "created_at": utc(), "label": args.label,
        "source_commit": (command(["git", "rev-parse", "HEAD"]) if compiler_worktree is None else
                          subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=compiler_worktree, text=True).strip()),
        "compiler_fingerprint": fingerprint,
        "driver_sha256": digest(args.driver),
        "reference_driver_sha256": digest(args.reference_driver) if args.reference_driver else None,
        "protocol_sha256": digest(FIXTURE / "optimization-protocol.json"),
        "objective_sha256": digest(FIXTURE / "optimization-objective.json"),
        "fixture_sha256": digest(FIXTURE / "cases.json"),
        "baseline_sha256": digest(FIXTURE / "baseline-m3-mini.json"),
        "runner_sha256": digest(__file__),
        "rustc": command(["rustc", "--version"]),
        "machine": {"platform": platform.platform(), "processor": platform.machine()},
    })
    print(args.output)


def validate(actual, expected):
    if len(actual) != len(expected) or not all(
        isinstance(a, (int, float)) and math.isfinite(a) and math.isfinite(b)
        and math.isclose(a, b, rel_tol=1e-10, abs_tol=1e-9)
        for a, b in zip(actual, expected)
    ):
        raise ValueError("finite C live-out comparison failed")
    return {"count": len(expected), "finite": True,
            "max_absolute_error": max((abs(a - b) for a, b in zip(actual, expected)), default=0)}


def execute(argv, expected):
    started = time.perf_counter()
    process = subprocess.run(list(map(str, argv)), capture_output=True, text=True, timeout=180)
    if process.returncode:
        raise RuntimeError(f"driver exited {process.returncode}: {process.stderr[-2000:]}")
    result = json.loads(process.stdout.strip().splitlines()[-1])
    if result.get("status", "ok") != "ok":
        raise RuntimeError(str(result))
    validation = validate(result["values"], expected)
    sample, = result["samples_seconds"]
    if not math.isfinite(sample) or sample <= 0:
        raise ValueError("nonpositive or nonfinite timing")
    return {"seconds": sample, "process_seconds": time.perf_counter() - started,
            "validation": validation}


def samples_summary(values):
    return {"samples_seconds": values, "median_seconds": statistics.median(values),
            "minimum_seconds": min(values), "maximum_seconds": max(values)}


def run(args):
    spec, cases = protocol()
    frozen = read(args.freeze)
    fresh_baseline = frozen["schema"] == FRESH_SCHEMA
    controlled = fresh_baseline or frozen["schema"] == "mech.polybench.frozen-candidate.v2"
    controls = {}
    if controlled:
        incumbent_driver = getattr(args, "incumbent_driver", None)
        if incumbent_driver is None or args.reference_driver is None or args.samples != 5:
            raise ValueError("controlled formal evaluation requires both controls and exactly five blocks")
        working_baseline = frozen.get("working_baseline_label")
        if working_baseline and not frozen.get("report_only"):
            raise ValueError("a working baseline requires a report-only freeze")
        controls = control_freeze_fields(incumbent_driver, working_baseline)
        if fresh_baseline:
            controls["reporting_protocol_sha256"] = digest(REPORTING_PROTOCOL)
    for key, value in {
        **controls,
        "compiler_fingerprint": (compiler_fingerprint(frozen["compiler_worktree"])
                                 if "compiler_worktree" in frozen else compiler_fingerprint()),
        "driver_sha256": digest(args.driver),
        "reference_driver_sha256": digest(args.reference_driver) if args.reference_driver else None,
        "protocol_sha256": digest(FIXTURE / "optimization-protocol.json"),
        "objective_sha256": digest(FIXTURE / "optimization-objective.json"),
        "fixture_sha256": digest(FIXTURE / "cases.json"),
        "baseline_sha256": digest(FIXTURE / "baseline-m3-mini.json"),
        "runner_sha256": digest(__file__),
    }.items():
        if frozen[key] != value:
            raise ValueError(f"candidate changed after freeze: {key}")
    if "component_selection" in frozen:
        selected = frozen["component_selection"]
        if "MECH_NATIVE_GENERATOR_F64_HOMES" in os.environ:
            raise ValueError("component formal candidate must keep its absent-setting Typed default")
        if digest(selected["receipt_path"]) != selected["receipt_sha256"]:
            raise ValueError("component selection receipt changed after freeze")
        for key, path in (("statistics_module_sha256", Path(__file__).with_name("polybench_component.py")),
                          ("component_policy_sha256", FIXTURE / "component-retention-policy-v1.json"),
                          ("target_policy_sha256", FIXTURE / "optimization-target-policy-v10.json")):
            if digest(path) != selected[key]:
                raise ValueError("component handoff changed after freeze: " + key)
    if args.samples < 5:
        raise ValueError("qualification requires at least five samples")
    if args.output.exists():
        raise ValueError("a timing receipt cannot be overwritten")
    baseline = read(FIXTURE / "baseline-m3-mini.json")
    receipt = {"schema": "mech.polybench.partition-timings.v1", "created_at": utc(),
               "partition": args.partition, "freeze_sha256": digest(args.freeze),
               "candidate": frozen, "samples_per_comparison": args.samples,
               "dataset": spec["dataset"], "numeric_profile": spec["numeric_profile"],
               "timing_boundaries": baseline["timing_boundaries"],
               "validation_boundary": baseline["validation_boundary"],
               "baseline_replay": bool(args.reference_driver), "runs": {}, "complete": False}
    if args.reference_driver and digest(args.reference_driver) != baseline["driver_sha256"]:
        raise ValueError("reference executable is not the pinned baseline driver")
    write(args.output, receipt)
    with tempfile.TemporaryDirectory(prefix="mech-polybench-inputs-") as temp:
        for case_index, name in enumerate(spec[args.partition]):
            case = cases[name]
            binary = args.c_build / name
            c_hash = digest(binary)
            if c_hash != baseline["runs"][f"{name}-mini"]["c_binary_sha256"]:
                raise ValueError(f"C executable differs from pinned baseline: {name}")
            inputs = Path(temp) / f"{name}.json"
            write(inputs, case["inputs"])
            source = FIXTURE / f"{name}.mec"
            observations = []
            comparisons = {}
            receipt["runs"][name] = {"source_sha256": digest(source),
                                    "c_binary_sha256": c_hash,
                                    "input_sha256": digest(inputs),
                                    "observations": observations, "comparisons": comparisons}
            for mode in ("kernel", "fresh"):
                actors = ["mech", "c"] + (["reference"] if args.reference_driver else [])
                if controlled and mode == "kernel" and (fresh_baseline or args.partition == "optimization"):
                    actors.append("incumbent")
                for pair in range(args.samples):
                    order = CONTROLS.actor_order(actors, pair, case_index)
                    for actor in order:
                        argv = ([binary, "1"] + (["fresh"] if mode == "fresh" else [])
                                if actor == "c" else
                                [{"mech": args.driver, "reference": args.reference_driver,
                                  "incumbent": getattr(args, "incumbent_driver", None)}[actor],
                                 source, inputs, "1"])
                        observation = {"actor": actor, "mode": mode, "pair": pair,
                                       **execute(argv, case["expected"])}
                        observations.append(observation)
                        # Preserve every completed observation even if a later actor fails.
                        write(args.output, receipt)
                comparison = {
                    actor: samples_summary([row["seconds"] for row in observations
                                            if row["actor"] == actor and row["mode"] == mode])
                    for actor in actors
                }
                comparison["median_mech_over_c"] = (
                    comparison["mech"]["median_seconds"] / comparison["c"]["median_seconds"])
                comparisons[mode] = comparison
            receipt["runs"][name] = {"source_sha256": digest(source),
                                    "c_binary_sha256": c_hash,
                                    "input_sha256": digest(inputs),
                                    "observations": observations, "comparisons": comparisons}
            write(args.output, receipt)
            print(json.dumps({"partition": args.partition, "kernel": name,
                              "mech_over_c": comparisons["kernel"]["median_mech_over_c"]}),
                  flush=True)
    receipt["complete"] = True
    receipt["completed_at"] = utc()
    write(args.output, receipt)


def geomean(values):
    return math.exp(statistics.mean(math.log(value) for value in values))


def aggregate(names, runs, baseline=None):
    rows = [runs[name] for name in names]
    if baseline is None:
        speedups = [row["comparisons"]["kernel"]["reference"]["median_seconds"] /
                    row["comparisons"]["kernel"]["mech"]["median_seconds"] for row in rows]
    else:
        speedups = [baseline["runs"][f"{name}-mini"]["comparisons"]["kernel"]["mech"]["median_seconds"] /
                    runs[name]["comparisons"]["kernel"]["mech"]["median_seconds"] for name in names]
    ratios = [row["comparisons"]["kernel"]["median_mech_over_c"] for row in rows]
    total_mech = sum(row["comparisons"]["kernel"]["mech"]["median_seconds"] for row in rows)
    total_c = sum(row["comparisons"]["kernel"]["c"]["median_seconds"] for row in rows)
    result = {"count": len(names), "total_mech_over_c_kernel": total_mech / total_c,
              "median_speedup": statistics.median(speedups), "minimum_speedup": min(speedups),
              "maximum_speedup": max(speedups),
              "regressions_over_five_percent": sum(speed < 1 / 1.05 for speed in speedups),
              "geomean_mech_over_c_kernel": geomean(ratios),
              "geomean_mech_over_c_fresh": geomean([
                  row["comparisons"]["fresh"]["median_mech_over_c"] for row in rows]),
              "faster_than_c_kernel": sum(ratio < 1 for ratio in ratios),
              "worst_mech_over_c_kernel": max(ratios),
              "sum_mech_median_seconds": total_mech}
    if baseline is not None:
        result["geomean_speedup_from_recorded_baseline"] = geomean(speedups)
    else:
        result["speedup_summary_baseline"] = "Original reference executable measured in this campaign"
    if all("reference" in row["comparisons"]["kernel"] for row in rows):
        paired = [
            row["comparisons"]["kernel"]["reference"]["median_seconds"]
            / row["comparisons"]["kernel"]["mech"]["median_seconds"] for row in rows]
        result["geomean_speedup_from_contemporaneous_baseline"] = geomean(paired)
        result["contemporaneous_regressions_over_five_percent"] = sum(
            speed < 1 / 1.05 for speed in paired)
        result["minimum_contemporaneous_speedup"] = min(paired)
    return result


def ratio_change(previous, current):
    return {"previous_mech_over_c": previous, "new_mech_over_c": current,
            "speedup_percent": 100 * (previous / current - 1)}


def partition_comparison(receipt, names):
    """Derive both columns from the exact same complete set of fresh blocks."""
    frozen = receipt["candidate"]
    if not receipt["complete"] or frozen["schema"] != FRESH_SCHEMA:
        raise ValueError("a completed fresh-baseline campaign is required")
    if frozen["reporting_protocol_sha256"] != digest(REPORTING_PROTOCOL):
        raise ValueError("fresh-baseline rules changed after freeze")
    rules = read(REPORTING_PROTOCOL)
    count = rules["samples_per_actor_case"]
    if (receipt["samples_per_comparison"] != count or len(names) != 15
            or set(receipt["runs"]) != set(names) or len(set(names)) != len(names)):
        raise ValueError("paired reporting requires all fifteen programs and all five blocks")
    totals = {actor: [] for actor in ("incumbent", "mech", "c")}
    programs = []
    for index, name in enumerate(names):
        run = receipt["runs"][name]
        observations = run["observations"]
        expected = [(mode, pair, actor) for mode in ("kernel", "fresh") for pair in range(count)
                    for actor in CONTROLS.actor_order(rules[mode + "_actors"], pair, index)]
        actual = [(row["mode"], row["pair"], row["actor"]) for row in observations]
        if actual != expected:
            raise ValueError(f"incomplete or reordered fresh-baseline blocks: {name}")
        for mode in ("kernel", "fresh"):
            for actor in rules[mode + "_actors"]:
                values = [row["seconds"] for row in observations if row["mode"] == mode and row["actor"] == actor]
                if not all(math.isfinite(value) and value > 0 for value in values):
                    raise ValueError(f"invalid fresh-baseline observation: {name}")
                if run["comparisons"][mode][actor] != samples_summary(values):
                    raise ValueError(f"sample summary differs from fresh observations: {name}")
                if mode == "kernel" and actor in totals:
                    totals[actor].append(statistics.median(values))
            summary = run["comparisons"][mode]
            if summary["median_mech_over_c"] != summary["mech"]["median_seconds"] / summary["c"]["median_seconds"]:
                raise ValueError(f"Mech/C differs from the measured medians: {name}")
        c = totals["c"][-1]
        programs.append({"program": name, **ratio_change(totals["incumbent"][-1] / c, totals["mech"][-1] / c)})
    c_total = math.fsum(totals["c"])
    return {"partition": receipt["partition"], "count": len(programs), "freeze_sha256": receipt["freeze_sha256"],
            "incumbent": frozen["incumbent"], "candidate_driver_sha256": frozen["driver_sha256"],
            "reporting_protocol_sha256": frozen["reporting_protocol_sha256"],
            "total_runtime": ratio_change(math.fsum(totals["incumbent"]) / c_total, math.fsum(totals["mech"]) / c_total),
            "equal_weight_geometric_mean": ratio_change(geomean(row["previous_mech_over_c"] for row in programs),
                                                        geomean(row["new_mech_over_c"] for row in programs)),
            "programs_by_descending_new_ratio": sorted(programs, key=lambda row: -row["new_mech_over_c"])}


def report_partition(args):
    split, _ = protocol()
    receipt = read(args.receipt)
    result = partition_comparison(receipt, split[receipt["partition"]])
    result["receipt_sha256"] = digest(args.receipt)
    if args.output.exists():
        raise ValueError("a comparison cannot be overwritten")
    write(args.output, result)
    print(json.dumps({key: result[key] for key in ("partition", "total_runtime", "equal_weight_geometric_mean")}))


def goal_score(aggregates, frozen_objective_sha256=None):
    objective_sha256 = digest(FIXTURE / "optimization-objective.json")
    if frozen_objective_sha256 not in (None, objective_sha256):
        raise ValueError("the frozen objective differs from the current optimization goal")
    objective = read(FIXTURE / "optimization-objective.json")["primary"]
    group = aggregates[objective["partition"]]
    if group["count"] != 15:
        raise ValueError("the primary score requires all fifteen holdout programs")
    score = group[objective["aggregate"]]
    if not math.isfinite(score) or score <= 0:
        raise ValueError("the primary score must be finite and positive")
    target = objective["target_strictly_below"]
    return {"partition": objective["partition"], "metric": objective["aggregate"],
            "value": score, "target_strictly_below": target,
            "achieved": score < target,
            "objective_sha256": objective_sha256,
            "objective_frozen_with_candidate": frozen_objective_sha256 is not None,
            "sum_mech_median_seconds": group["sum_mech_median_seconds"]}


def summarize(args):
    spec, _ = protocol()
    left, right = read(args.optimization), read(args.holdout)
    fresh_baseline = left["candidate"]["schema"] == FRESH_SCHEMA
    if left["candidate"].get("report_only"):
        raise ValueError("a report-only measurement cannot enter formal confirmation")
    baseline = None if fresh_baseline else read(FIXTURE / "baseline-m3-mini.json")
    assert left["complete"] and right["complete"]
    assert left["partition"] == "optimization" and right["partition"] == "holdout"
    assert left["freeze_sha256"] == right["freeze_sha256"]
    assert left["candidate"] == right["candidate"]
    for receipt in (left, right):
        assert receipt["candidate"]["protocol_sha256"] == digest(FIXTURE / "optimization-protocol.json")
        assert receipt["candidate"]["baseline_sha256"] == digest(FIXTURE / "baseline-m3-mini.json")
    assert set(left["runs"]) == set(spec["optimization"])
    assert set(right["runs"]) == set(spec["holdout"])
    runs = left["runs"] | right["runs"]
    groups = {key: spec[key] for key in ("optimization", "holdout")}
    groups["all"] = sorted(runs)
    result = {"schema": "mech.polybench.performance-progress.v1", "created_at": utc(),
              "candidate": left["candidate"], "freeze_sha256": left["freeze_sha256"],
              "optimization_receipt_sha256": digest(args.optimization),
              "holdout_receipt_sha256": digest(args.holdout),
              "aggregates": {key: aggregate(names, runs, baseline) for key, names in groups.items()}}
    if fresh_baseline:
        result["matched_comparisons"] = {
            receipt["partition"]: partition_comparison(receipt, spec[receipt["partition"]])
            for receipt in (left, right)
        }
    if fresh_baseline or result["candidate"]["schema"] == "mech.polybench.frozen-candidate.v2":
        frozen = result["candidate"]
        for key, path in (("control_module_sha256", CONTROL_MODULE),
                          ("confirmation_protocol_sha256", CONFIRMATION_PROTOCOL),
                          ("selection_policy_sha256", SELECTION_POLICY)):
            if frozen[key] != digest(path):
                raise ValueError(f"confirmation rules changed after freeze: {key}")
        if not fresh_baseline and any(row["actor"] == "incumbent" for run in right["runs"].values()
               for row in run["observations"]):
            raise ValueError("the incumbent control must never enter holdout evaluation")
        confirmation = CONTROLS.analyze(spec["optimization"], left["runs"], read(CONFIRMATION_PROTOCOL))
        confirmation.update(incumbent=frozen["incumbent"],
                            confirmation_protocol_sha256=frozen["confirmation_protocol_sha256"],
                            selection_policy_sha256=frozen["selection_policy_sha256"])
        result["confirmation"] = confirmation
    result["goal"] = goal_score(result["aggregates"], result["candidate"].get("objective_sha256"))
    write(args.output, result)
    if args.history:
        history = read(args.history) if args.history.exists() else {
            "schema": "mech.polybench.performance-history.v1", "entries": []}
        label = result["candidate"]["label"]
        if any(row["candidate"]["label"] == label for row in history["entries"]):
            raise ValueError(f"history already contains {label}")
        history["entries"].append(result)
        write(args.history, history)
    print(json.dumps({"goal": result["goal"], "aggregates": result["aggregates"]}, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="command", required=True)
    frozen = modes.add_parser("freeze")
    frozen.add_argument("--label", required=True)
    frozen.add_argument("--driver", type=Path, required=True)
    frozen.add_argument("--reference-driver", type=Path)
    frozen.add_argument("--incumbent-driver", type=Path, required=True)
    frozen.add_argument("--component-selection-receipt", type=Path)
    frozen.add_argument("--compiler-worktree", type=Path)
    frozen.add_argument("--report-only", action="store_true", help="freeze a comparison outside formal promotion")
    frozen.add_argument("--working-baseline-label", help="identify the explicitly supplied comparison driver for a report-only run")
    frozen.add_argument("--output", type=Path, required=True)
    frozen.set_defaults(action=freeze)
    runner = modes.add_parser("run")
    runner.add_argument("--partition", choices=("optimization", "holdout"), required=True)
    runner.add_argument("--driver", type=Path, required=True)
    runner.add_argument("--reference-driver", type=Path)
    runner.add_argument("--incumbent-driver", type=Path)
    runner.add_argument("--c-build", type=Path, required=True)
    runner.add_argument("--freeze", type=Path, required=True)
    runner.add_argument("--samples", type=int, default=5)
    runner.add_argument("--output", type=Path, required=True)
    runner.set_defaults(action=run)
    report = modes.add_parser("compare", help="report paired Mech/C ratios from one fresh partition")
    report.add_argument("--receipt", type=Path, required=True)
    report.add_argument("--output", type=Path, required=True)
    report.set_defaults(action=report_partition)
    summary = modes.add_parser("summarize")
    summary.add_argument("--optimization", type=Path, required=True)
    summary.add_argument("--holdout", type=Path, required=True)
    summary.add_argument("--output", type=Path, required=True)
    summary.add_argument("--history", type=Path)
    summary.set_defaults(action=summarize)
    args = parser.parse_args()
    args.action(args)


if __name__ == "__main__":
    main()
