#!/usr/bin/env python3
"""Freeze, run, replay and record PolyBench component and integration campaigns."""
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
import tarfile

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
    if read(args.qualification).get("schema") == component.QUALIFICATION_V2:
        return freeze_v2(args)
    if args.accepted_driver is None:
        raise ValueError("the historical typed-F64 manifest requires --accepted-driver")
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
    if plan.get("schema") == component.PLAN_V2:
        return run_v2(args, plan)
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
    if plan.get("schema") == component.PLAN_V2:
        return analyze_v2(args, plan, campaign)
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



def archived_pin(path):
    path = (FIXTURE / path).resolve()
    path.relative_to(FIXTURE)
    return {"path": str(path.relative_to(FIXTURE)), "sha256": component.digest(path)}


def foundation_identity(reference):
    decision = read(FIXTURE / reference["path"])
    if (decision["schema"] != "mech.polybench.integration-foundation.v1"
            or decision["disposition"] not in ("retain_qualified", "accepted")):
        raise ValueError("invalid integration foundation decision")
    candidate_path = FIXTURE / decision["freeze"]["path"]
    qualification_path = FIXTURE / decision["qualification"]["path"]
    if (component.digest(candidate_path) != decision["freeze"]["sha256"]
            or component.digest(qualification_path) != decision["qualification"]["sha256"]):
        raise ValueError("integration foundation receipt changed")
    candidate = read(candidate_path)
    qualification = read(qualification_path)
    keys = ("compiler_fingerprint", "driver_sha256")
    if (not qualification["complete"] or any(qualification[key] != candidate[key] for key in keys)):
        raise ValueError("integration foundation qualification does not match the compiler")
    return {key: candidate[key] for key in (*keys, "source_commit")}


def verify_v2_manifest(plan, archived_tools=None):
    spec, cases = sources()
    component.validate_v2_plan(plan, spec["optimization"], read(FIXTURE / component.POLICY_V2))
    if not {"qualification", "foundation", "policy", "target",
                                   "protocol", "cases", "runner", "statistics"} <= plan["pinned_files"].keys():
        raise ValueError("component manifest provenance is incomplete")
    for name, entry in plan["pinned_files"].items():
        base = ROOT if name in ("runner", "statistics") else FIXTURE
        path = (base / entry["path"]).resolve()
        path.relative_to(base)
        data = (archived_tools["tools/" + Path(entry["path"]).name]
                if archived_tools is not None and base == ROOT else path.read_bytes())
        if hashlib.sha256(data).hexdigest() != entry["sha256"]:
            raise ValueError("component evidence changed: " + name)
    frozen = plan["pinned_files"]
    qualification = read(FIXTURE / frozen["qualification"]["path"])
    if (any(plan[key] != value for key, value in component.qualification_fields(qualification).items())
            or plan["case_evidence"] != qualification["case_evidence"]
            or any(frozen["evidence:" + name]["path"] != path
                   for name, path in qualification["evidence"].items())):
        raise ValueError("component manifest differs from its exact qualification")
    identity = foundation_identity(frozen["foundation"])
    if frozen["foundation"]["path"] != plan["foundation"] or any(
            plan["actors"]["A"][key] != value for key, value in identity.items()):
        raise ValueError("actor A differs from the admitted integration foundation")
    if plan["stage"] == "integration":
        for index, path in enumerate(plan["local_results"]):
            if frozen[f"local:{index}"]["path"] != path:
                raise ValueError("integration local result differs from its pinned receipt")
            result = read(FIXTURE / path)
            if (result["schema"] != component.RESULT_V2 or result["statistics"]["stage"] != "local"
                    or result["foundation"] != plan["foundation"]
                    or result["statistics"]["disposition"] not in (
                        "retain_supported_component", "retain_qualified_timing_unresolved")):
                raise ValueError("retained component was not qualified on this assembly foundation")
            replay_component(result, FIXTURE / result["archive"]["path"])
    return cases


def live_v2_identities(plan):
    root = Path(plan["worktree"])
    if fingerprint(root) != plan["actors"]["A"]["compiler_fingerprint"]:
        raise ValueError("integration compiler source changed")
    for actor in plan["actors"].values():
        if component.digest(actor["driver"]) != actor["driver_sha256"]:
            raise ValueError("component driver changed")
        if actor.get("external_runtime_files"):
            for path, sha in actor["external_runtime_files"].items():
                if component.digest(path) != sha:
                    raise ValueError("component runtime library changed")
    if current_environment() != plan["environment"] or plan["machine"] != machine_identity():
        raise ValueError("frozen component host or environment changed")


def current_environment():
    return {name: value for name, value in os.environ.items()
            if name.startswith(("MECH_", "DYLD_", "LD_"))}


def machine_identity():
    return {"platform": platform.platform(), "processor": platform.machine()}


def freeze_v2(args):
    spec, _ = sources()
    q_path = args.qualification.resolve().relative_to(FIXTURE)
    q = read(args.qualification)
    fields = component.qualification_fields(q)
    roles = component.ACTORS if fields["stage"] == "local" else ("A", "C")
    cases = component.plan_cases(fields, spec["optimization"])
    schedule = component.v2_schedule(cases, roles)
    canonical_path = FIXTURE / "training-experiments" / (fields["campaign_id"] + "-plan.json")
    if canonical_path.exists():
        raise ValueError("a component manifest already exists for this campaign")
    policy_path = FIXTURE / component.POLICY_V2
    selector = fields["selector"]
    environment = current_environment()
    if selector and selector["variable"] in environment:
        raise ValueError("the runner must own both modes of the component selector")
    pinned = {name: archived_pin(path) for name, path in {
        "qualification": q_path, "foundation": fields["foundation"], "policy": component.POLICY_V2,
        "target": component.TARGET_V2, "protocol": "optimization-protocol.json", "cases": "cases.json",
        **{"evidence:" + key: path for key, path in q["evidence"].items()},
        **{f"local:{i}": path for i, path in enumerate(fields["local_results"])},
    }.items()}
    for key, path in (("runner", Path(__file__)), ("statistics", Path(component.__file__))):
        pinned[key] = {"path": str(path.resolve().relative_to(ROOT)), "sha256": component.digest(path)}
    plan = {"schema": component.PLAN_V2, **fields, "created_at": utc(), "cases": cases,
            "worktree": str(args.worktree.resolve()), "case_evidence": q["case_evidence"],
            "environment": environment, "machine": machine_identity(), "pinned_files": pinned,
            "campaign_output": str(args.campaign_output.resolve()),
            "uncertainty": read(policy_path)["uncertainty"], "schedule": schedule,
            "observation_counts": {"optimization": len(schedule), "holdout": 0}}
    verify_v2_manifest(plan)
    live_v2_identities(plan)
    ledger = read(FIXTURE / "component-retention-ledger.json")
    if any(entry["campaign_id"] == plan["campaign_id"] for entry in ledger["entries"]):
        raise ValueError("the component campaign already exists")
    write_new(args.output, plan)
    print(args.output)


def run_v2(args, plan):
    cases = verify_v2_manifest(plan)
    canonical_path = FIXTURE / "training-experiments" / (plan["campaign_id"] + "-plan.json")
    frozen = subprocess.check_output(["git", "show", f"HEAD:{canonical_path.relative_to(ROOT)}"], cwd=ROOT)
    if hashlib.sha256(frozen).hexdigest() != component.digest(args.plan):
        raise ValueError("the exact component manifest must be committed before timing")
    if args.output.resolve() != Path(plan["campaign_output"]):
        raise ValueError("campaign output differs from the committed manifest")
    live_v2_identities(plan)
    directory = args.output.with_suffix("")
    directory.mkdir(exist_ok=False)
    for name in plan["cases"]:
        write_new(directory / f"{name}-inputs.json", cases[name]["inputs"])
    receipt = {"schema": component.CAMPAIGN_V2, "created_at": utc(), "campaign_id": plan["campaign_id"],
               "plan_sha256": component.digest(args.plan), "complete": False,
               "observations": [], "holdout_observations": 0}
    write_new(args.output, receipt)
    events = directory / "processes.jsonl"
    total = len(plan["schedule"])
    block_size = len(plan["cases"]) * len(plan["actors"])
    with events.open("x") as log:
        for cell in plan["schedule"]:
            if cell["sequence"] and cell["sequence"] % (6 * block_size) == 0:
                live_v2_identities(plan)
            actor = plan["actors"][cell["actor"]]
            name = cell["case"]
            env = os.environ.copy()
            if actor["setting"] is not None:
                env[plan["selector"]["variable"]] = actor["setting"]
            argv = [actor["driver"], str(FIXTURE / f"{name}.mec"),
                    str(directory / f"{name}-inputs.json"), "1"]
            stem = f'{cell["sequence"]:04d}-{name}-{cell["actor"]}'
            stdout, stderr = directory / (stem + ".stdout"), directory / (stem + ".stderr")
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
            seconds, = raw["samples_seconds"]
            row = {**cell, "seconds": seconds, "pid": child.pid, "command": argv,
                   "setting": actor["setting"], "driver_sha256": actor["driver_sha256"], "exit_code": code,
                   "execution_report": raw["report"], "stdout": stdout.name, "stderr": stderr.name,
                   "stdout_sha256": component.digest(stdout), "stderr_sha256": component.digest(stderr)}
            component.audit_v2_row(plan, row, raw, cases[name]["expected"])
            log.write(json.dumps(row, allow_nan=False) + "\n")
            log.flush()
            receipt["observations"].append(row)
            observed = len(receipt["observations"])
            if observed % (6 * block_size) == 0:
                print(f"Retained {observed} of {total} observations", flush=True)
    live_v2_identities(plan)
    verify_v2_manifest(plan)
    component.v2_samples(plan, receipt["observations"])
    receipt.update(complete=True, finished_at=utc())
    write_progress(args.output, receipt)


def audit_v2_campaign(plan, campaign, cases, read_raw):
    if (campaign["schema"] != component.CAMPAIGN_V2 or campaign["campaign_id"] != plan["campaign_id"]
            or campaign["complete"] is not True or campaign["holdout_observations"] != 0):
        raise ValueError("component campaign is incomplete or out of scope")
    component.v2_samples(plan, campaign["observations"])
    for row in campaign["observations"]:
        stem = f'{row["sequence"]:04d}-{row["case"]}-{row["actor"]}'
        for stream in ("stdout", "stderr"):
            if row[stream] != stem + "." + stream:
                raise ValueError("component raw observation identity changed")
            data = read_raw(row[stream])
            if hashlib.sha256(data).hexdigest() != row[stream + "_sha256"]:
                raise ValueError("component raw observation changed")
            if stream == "stdout":
                raw = json.loads(data.strip().splitlines()[-1])
        component.audit_v2_row(plan, row, raw, cases[row["case"]]["expected"])
    return component.analyze_v2(plan, campaign["observations"])


def analyze_v2(args, plan, campaign):
    if campaign["plan_sha256"] != component.digest(args.plan):
        raise ValueError("component campaign uses another manifest")
    cases = verify_v2_manifest(plan)
    raw_dir = args.campaign.with_suffix("")
    result = audit_v2_campaign(plan, campaign, cases, lambda name: (raw_dir / name).read_bytes())
    receipt = {"schema": component.RESULT_V2, "campaign_id": plan["campaign_id"], "created_at": utc(),
               "foundation": plan["foundation"], "qualification": plan["pinned_files"]["qualification"],
               "plan_sha256": campaign["plan_sha256"], "campaign_sha256": component.digest(args.campaign),
               "compiler_fingerprint": plan["actors"]["C"]["compiler_fingerprint"],
               "driver_sha256": plan["actors"]["C"]["driver_sha256"], "statistics": result}
    if bool(args.archive) != bool(args.archive_repository_path):
        raise ValueError("--archive and --archive-repository-path are required together")
    if args.archive:
        (FIXTURE / args.archive_repository_path).resolve().relative_to(FIXTURE)
        archive_campaign(args.archive, args.plan, args.campaign, raw_dir)
        receipt["archive"] = {"path": args.archive_repository_path, "sha256": component.digest(args.archive)}
    write_new(args.output, receipt)
    print(json.dumps({key: result[key] for key in ("qualification", "local_timing", "integration",
                                                   "disposition", "groups")}, indent=2))


def archive_campaign(output, plan, campaign, raw_dir):
    with tarfile.open(output, "x:gz") as archive:
        archive.add(plan, arcname="plan.json")
        archive.add(campaign, arcname="campaign.json")
        for path in (Path(__file__), Path(component.__file__)):
            archive.add(path, arcname="tools/" + path.name)
        for path in sorted(raw_dir.iterdir()):
            archive.add(path, arcname="raw/" + path.name)


def read_archive(path, receipt):
    """Read only named archive members and validate their digest before replay."""
    if component.digest(path) != receipt["archive"]["sha256"]:
        raise ValueError("component result archive changed")
    with tarfile.open(path, "r:gz") as archive:
        members = {member.name: archive.extractfile(member).read() for member in archive if member.isfile()}
    for key in ("plan", "campaign"):
        if hashlib.sha256(members[key + ".json"]).hexdigest() != receipt[key + "_sha256"]:
            raise ValueError("component archived plan or campaign changed")
    return json.loads(members["plan.json"]), json.loads(members["campaign.json"]), members


def replay_component(receipt, archive_path):
    plan, campaign, raw = read_archive(archive_path, receipt)
    canonical = FIXTURE / "training-experiments" / (plan["campaign_id"] + "-plan.json")
    if component.digest(canonical) != receipt["plan_sha256"]:
        raise ValueError("archived component manifest differs from its preregistration")
    cases = verify_v2_manifest(plan, archived_tools=raw)
    for name in plan["cases"]:
        if json.loads(raw[f"raw/{name}-inputs.json"]) != cases[name]["inputs"]:
            raise ValueError("component input differs from its frozen fixture")
    if [json.loads(line) for line in raw["raw/processes.jsonl"].splitlines()] != campaign["observations"]:
        raise ValueError("component process journal does not match the campaign")
    stats = audit_v2_campaign(plan, campaign, cases, lambda name: raw["raw/" + name])
    if (receipt["schema"] != component.RESULT_V2 or campaign["plan_sha256"] != receipt["plan_sha256"]
            or receipt["statistics"] != stats or receipt["campaign_id"] != plan["campaign_id"]
            or receipt["foundation"] != plan["foundation"]
            or receipt["qualification"] != plan["pinned_files"]["qualification"]
            or any(receipt[key] != plan["actors"]["C"][key]
                   for key in ("compiler_fingerprint", "driver_sha256"))):
        raise ValueError("component result does not reproduce from its frozen evidence")
    return plan


def replay(args):
    receipt = read(args.result)
    replay_component(receipt, args.archive or FIXTURE / receipt["archive"]["path"])
    print(json.dumps({"campaign_id": receipt["campaign_id"], "replayed": True}))


def record(args):
    receipt = read(args.result)
    plan = replay_component(receipt, FIXTURE / receipt["archive"]["path"])
    result_reference = archived_pin(args.result.resolve().relative_to(FIXTURE))
    ledger = read(args.ledger)
    if any(row["campaign_id"] == receipt["campaign_id"] for row in ledger["entries"]):
        raise ValueError("component campaign is already recorded")
    stats = receipt["statistics"]
    ledger["entries"].append({
        "campaign_id": receipt["campaign_id"], "component_id": stats["component_id"],
        "stage": stats["stage"], "previous_ledger_sha256": component.digest(args.ledger),
        "result": result_reference, "foundation": receipt["foundation"],
        "source": {"compiler_fingerprint": receipt["compiler_fingerprint"],
                   "driver_sha256": receipt["driver_sha256"], "qualification": receipt["qualification"],
                   "implementations": plan["implementations"]},
        **{key: stats[key] for key in ("qualification", "local_timing", "integration", "disposition",
                                      "production_promoted", "performance_observations", "holdout_observations")},
    })
    ledger["schema"] = "mech.polybench.component-retention-ledger.v2"
    write_new(args.output, ledger)


def verify_v2_selection(receipt_path, compiler_fingerprint, driver_sha256):
    receipt = read(receipt_path)
    stats = receipt["statistics"]
    if (stats["stage"] != "integration" or not stats["selected_for_formal"]
            or receipt["compiler_fingerprint"] != compiler_fingerprint or receipt["driver_sha256"] != driver_sha256):
        raise ValueError("component requires an all-15 integration screen on this exact assembled compiler")
    plan = replay_component(receipt, FIXTURE / receipt["archive"]["path"])
    history = read(FIXTURE / "performance-history.json")
    if any(entry["candidate"].get("component_selection", {}).get("campaign_id") == plan["campaign_id"]
           for entry in history["entries"]):
        raise ValueError("component integration campaign already supplied a formal confirmation")
    if current_environment() != plan["environment"]:
        raise ValueError("formal component candidate requires its ordinary compiler environment")
    return {"campaign_id": plan["campaign_id"], "receipt_path": str(Path(receipt_path).resolve()),
            "receipt_sha256": component.digest(receipt_path), "schema": component.RESULT_V2,
            "archive": receipt["archive"], "assembler": plan["actors"]["C"], "statistics": stats,
            "local_results": plan["local_results"], "environment": plan["environment"]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="command", required=True)
    freeze_parser = modes.add_parser("freeze")
    freeze_parser.add_argument("--worktree", type=Path, required=True)
    freeze_parser.add_argument("--qualification", type=Path, required=True)
    freeze_parser.add_argument("--accepted-driver", type=Path, help="historical v1 only")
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
    analyzer.add_argument("--archive", type=Path)
    analyzer.add_argument("--archive-repository-path")
    analyzer.set_defaults(action=analyze)
    replayer = modes.add_parser("replay")
    replayer.add_argument("--result", type=Path, required=True)
    replayer.add_argument("--archive", type=Path)
    replayer.set_defaults(action=replay)
    recorder = modes.add_parser("record")
    recorder.add_argument("--result", type=Path, required=True)
    recorder.add_argument("--ledger", type=Path, default=FIXTURE / "component-retention-ledger.json")
    recorder.add_argument("--output", type=Path, required=True)
    recorder.set_defaults(action=record)
    args = parser.parse_args()
    args.action(args)


if __name__ == "__main__":
    main()
