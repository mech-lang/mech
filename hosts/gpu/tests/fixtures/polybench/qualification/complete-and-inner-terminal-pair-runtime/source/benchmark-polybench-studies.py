#!/usr/bin/env python3
"""Prospective paired boundary measurements for targeted compiler changes and one assembled milestone."""

import argparse
import hashlib
import json
import platform
import runpy
import subprocess
from pathlib import Path
from types import SimpleNamespace

HERE = Path(__file__).resolve().parent
PRIMARY = ("whole", "entry")
LANES = (*PRIMARY, "direct")
FORMS = ("original", "decoded")


def read(path):
    return json.loads(Path(path).read_bytes())


def sha(path):
    with Path(path).open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def pin(path):
    path = Path(path).resolve()
    return {"path": str(path), "sha256": sha(path)}


def verify(ref):
    path = Path(ref["path"])
    require(sha(path) == ref["sha256"], f"Pinned file changed: {path}")
    return path


def write(path, value):
    with path.open("x") as out:
        print(json.dumps(value, indent=2, allow_nan=False), file=out)


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def source_paths(repo, campaign):
    base = repo / "hosts/gpu/tests/fixtures/polybench"
    return {
        "statistics": campaign,
        "validation": repo / "scripts/qualify-polybench-compact-call.py",
        "cases": base / "cases.json",
        "split": base / "optimization-protocol.json",
        "strict": base / "baseline-m3-mini.json",
        "runner": HERE / "benchmark-polybench-boundaries.py",
        "study_runner": Path(__file__).resolve(),
        "reporter": repo / "scripts/report-polybench-boundaries.py",
    }


def declare(args, sources):
    cases = args.case
    optimization = read(sources["split"])["optimization"]
    require(
        cases and len(set(cases)) == len(cases) and set(cases) <= set(optimization),
        "Declare distinct optimization cases",
    )
    args.out.mkdir(parents=True, exist_ok=False)
    write(
        args.out / "intent.json",
        {
            "schema": "mech.polybench.boundary-study.intent.v1",
            "name": args.name,
            "optimization_cases": cases,
            "source_evidence": [pin(p) for p in args.evidence],
            "hypothesis": args.reason,
            "selection": "optimization only",
            "calls_timed": 0,
            "split": pin(sources["split"]),
        },
    )


def bind_cases(args, sources, names):
    pair = {k: read(p) for k, p in (("A", args.a), ("B", args.b))}
    shared = runpy.run_path(str(sources["runner"]))
    validation = runpy.run_path(str(sources["validation"]))
    for arm in pair.values():
        require(
            arm["schema"] == "mech.polybench.candidate-arm.v1" and arm["unscored"],
            "Expected validated prospective worker arm",
        )
        verify(arm["host"])
        verify(arm["entry_qualification"])
        require(
            arm["boundary_workers"]["driver"]["sha256"]
            == arm["inventory"]["compiler"]["sha256"],
            "Arm compiler differs",
        )
    # This study compares a deliberate compact runtime change. The host and
    # toolchain are still identical, and each arm retains its own runtime pin.
    hosts = {role: read(verify(arm["host"])) for role, arm in pair.items()}
    require(
        set(hosts["A"]) == set(hosts["B"]) == {"files", "rustc", "runtime_tree"}
        and hosts["A"]["files"] == hosts["B"]["files"]
        and hosts["A"]["rustc"] == hosts["B"]["rustc"],
        "Mech arms used different timing hosts or toolchains",
    )
    selected = {k: v["inventory"] for k, v in pair.items()}
    c_index = read(args.c)
    strict = read(sources["strict"])["runs"]
    require(
        c_index["schema"] == "mech.polybench.strict-c-complete-suite.v1"
        and c_index["complete"]
        and c_index["calls_timed"] == 0,
        "Incomplete C controls",
    )
    actors = {l: {} for l in LANES}
    changes = []
    link_changes = []
    for name in names:
        c = c_index["cases"][name]
        verify(c["qualification"])
        chosen = {}
        decoded = {}
        for role, arm in pair.items():
            forms = {}
            for form in FORMS:
                original = arm["inventory"]["cases"][name][form]
                for key in ("object", "metadata", "worker"):
                    verify(original[key])
                declared = arm["boundary_workers"]["cases"][name][form]
                forms[form] = shared["bind_mech"](
                    name, role, form, declared, {"arms": selected}
                )
            require(
                set(forms["original"]) == set(forms["decoded"]),
                "Direct availability differs between forms",
            )
            for lane, actor in forms["original"].items():
                require(
                    actor["expected"] == forms["decoded"][lane]["expected"],
                    "Form output disagreement",
                )
            chosen[role] = forms["original"]
            decoded[role] = forms["decoded"]
        baseline, candidate = (selected[r]["cases"][name] for r in ("A", "B"))
        changed = []
        for form in FORMS:
            a, b = baseline[form], candidate[form]
            for k in ("source_sha256", "packets_sha256"):
                require(a[k] == b[k], f"{name}: mismatched {k}")
            for role, record in (("A", a), ("B", b)):
                require(
                    record["runtime_sha256"] == hosts[role]["runtime_tree"],
                    f"{name}: unpinned {role} runtime",
                )
            ordinary_links = []
            for record in (a, b):
                flags = validation["compact_runtime_flags"](verify(record["object"]))
                command = record["link"]
                require(command[1 : 1 + len(flags)] == flags, f"{name}: runtime import flags differ")
                ordinary_links.append([command[0], *command[1 + len(flags) :]])
            require(ordinary_links[0] == ordinary_links[1], f"{name}: mismatched base link")
            require(
                a["qualified"]["actual"]["liveout_sha256"]
                == b["qualified"]["actual"]["liveout_sha256"],
                "Mech outputs differ",
            )
            changed.append(a["object"]["sha256"] != b["object"]["sha256"])
        require(
            changed[0] == changed[1], f"{name}: original and decoded selection differs"
        )
        if changed[0]:
            changes.append(name)
        linked_changed = any(
            chosen["A"][lane]["sha256"] != chosen["B"][lane]["sha256"]
            for lane in PRIMARY
        )
        for lane in PRIMARY:
            af = decoded["A"][lane]
            bf = decoded["B"][lane]
            require(
                (af["sha256"] != bf["sha256"])
                == (chosen["A"][lane]["sha256"] != chosen["B"][lane]["sha256"]),
                f"{name}: {lane} link identity differs between forms",
            )
        if linked_changed:
            link_changes.append(name)
        for lane in LANES:
            if not all(lane in x for x in chosen.values()):
                continue
            cert = c["control" if lane == "whole" else "strict_kernel"]
            verify(cert)
            if lane != "whole":
                require(
                    cert["sha256"] == strict[name + "-mini"]["c_binary_sha256"],
                    "Wrong strict C",
                )
            vals = shared["output"](c["calls"]["actual"])
            for role in ("A", "B"):
                require(
                    all(
                        chosen[role][lane]["expected"][k] == vals[k]
                        for k in ("cells", "shapes")
                    ),
                    "C/Mech output geometry differs",
                )
            actors[lane][name] = {r: chosen[r][lane] for r in ("A", "B")}
            actors[lane][name]["C"] = {
                "argv": [cert["path"], "whole" if lane == "whole" else "1"],
                "sha256": cert["sha256"],
                "expected": vals,
            }
    return actors, changes, link_changes


def results(directory, keys):
    plan = read(directory / "plan.json")
    refs = {}
    report = runpy.run_path(str(verify(plan["sources"]["reporter"])))
    for key in keys:
        result = directory / key / "result.json"
        stage = plan["stages"][key]
        stats, _ = report["rows"](result.parent, stage, sha(directory / "plan.json"))
        require(
            stats["observations"] == 72 * len(stage["scope"]),
            "Missing primary observations",
        )
        if stage["scope"]:
            refs[key] = {
                "result": pin(result),
                "raw": pin(result.parent / "observations.jsonl"),
            }
        else:
            refs[key] = {"result": pin(result)}
    return refs


def plan_core(args, sources, population, groups, identity, kind, additional):
    actors, changed, linked = bind_cases(args, sources, population)
    protocol = runpy.run_path(str(sources["statistics"]))
    stages = {}
    study = "prospective-boundaries/" + identity
    for group in groups:
        for lane in LANES if kind != "component" else PRIMARY:
            name = group + "-" + lane
            scope = [n for n in population if n in actors[lane]]
            stages[name] = {
                "scope": scope,
                "population": population,
                "group": group,
                "lane": lane,
                "seed": protocol["seed"](study, name),
                "schedule": protocol["schedule"](study, name, scope),
            }
    return {
        "schema": "mech.polybench.prospective-boundaries.v1",
        "kind": kind,
        "id": identity,
        "sources": {k: pin(v) for k, v in sources.items()},
        "host": {"machine": platform.machine(), "system": platform.system()},
        "arms": {"A": pin(args.a), "B": pin(args.b)},
        "compilers": {
            r: read(p)["inventory"]["compiler"]
            for r, p in (("A", args.a), ("B", args.b))
        },
        "c_index": pin(args.c),
        "cases_with_changed_objects": changed,
        "cases_with_changed_linked_workers": linked,
        "actors": actors,
        "stages": stages,
        "boundaries": {
            "whole": "Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.",
            "entry": "Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.",
            "direct": "Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.",
        },
        **additional,
    }


def component(args, sources):
    intent = read(args.out / "intent.json")
    verify(intent["split"])
    for x in intent["source_evidence"]:
        verify(x)
    changed = intent["optimization_cases"]
    plan = plan_core(
        args,
        sources,
        changed,
        ("screen", "confirm"),
        intent["name"] + "/" + sha(args.out / "intent.json"),
        "component",
        {"intent": pin(args.out / "intent.json")},
    )
    require(
        set(changed) == set(plan["cases_with_changed_objects"]) | set(plan["cases_with_changed_linked_workers"]),
        "Declared scope differs from changed Objects and linked workers",
    )
    write(args.out / "plan.json", plan)


def retain(args):
    plan = read(args.out / "plan.json")
    require(plan["kind"] == "component", "Only component results can be retained")
    score = results(
        args.out,
        [phase + "-" + lane for phase in ("screen", "confirm") for lane in PRIMARY],
    )
    write(
        args.out / "retained.json",
        {
            "schema": "mech.polybench.boundary-component.retained.v1",
            "decision": args.reason,
            "scope": plan["cases_with_changed_objects"],
            "compilers": plan["compilers"],
            "intent": plan["intent"],
            "plan": pin(args.out / "plan.json"),
            "scores": score,
            "source_and_correctness": [pin(p) for p in args.evidence],
            "holdout_timing_used_for_selection": False,
        },
    )


def assembly(args, sources):
    population = read(sources["split"])["optimization"]
    retained = [read(p) for p in args.retained]
    expected = set()
    for record in retained:
        if record["schema"] == "mech.polybench.published-paired-component.v1":
            require(
                not record["holdout_timing_used_for_selection"]
                and set(record["scores"])
                == {p + "-" + lane for p in ("screen", "confirm") for lane in PRIMARY}
                and set(record["scope"]) <= set(population),
                "Previously published component lacks paired optimization-only evidence",
            )
            for ref in record["verified_files"]:
                verify(ref)
            for source in record["source_commits"]:
                subprocess.run(
                    [
                        "git",
                        "-C",
                        args.repo,
                        "merge-base",
                        "--is-ancestor",
                        source,
                        read(args.build)["source_commit"],
                    ],
                    check=True,
                )
            expected.update(record["scope"])
            continue
        require(
            record["schema"] == "mech.polybench.boundary-component.retained.v1"
            and not record["holdout_timing_used_for_selection"],
            "Expected optimization-only paired retention",
        )
        plan_ref = verify(record["plan"])
        verify(record["intent"])
        verified = results(
            plan_ref.parent,
            [phase + "-" + lane for phase in ("screen", "confirm") for lane in PRIMARY],
        )
        require(verified == record["scores"], "Retained observations differ")
        for p in record["source_and_correctness"]:
            verify(p)
        component_plan = read(plan_ref)
        changed = set(component_plan["cases_with_changed_objects"])
        changed.update(component_plan.get("cases_with_changed_linked_workers", []))
        stated = set(read(verify(record["intent"]))["optimization_cases"])
        require(
            changed == stated and set(record["scope"]) <= changed,
            "Retained scope does not match the measured component",
        )
        expected.update(changed)
    build = read(args.build)
    require(
        build["compiler_sha256"] == read(args.b)["inventory"]["compiler"]["sha256"],
        "Candidate build pin differs",
    )
    resolved = subprocess.check_output(
        [
            "git",
            "-C",
            args.repo,
            "rev-parse",
            "--verify",
            build["source_commit"] + "^{commit}",
        ],
        text=True,
    ).strip()
    require(build["source_commit"] == resolved, "Full source commit required")
    args.out.mkdir(parents=True, exist_ok=False)
    plan = plan_core(
        args,
        sources,
        population,
        ("optimization",),
        args.name + "/" + sha(args.build),
        "assembly",
        {
            "retained": [pin(p) for p in args.retained],
            "decision": args.reason,
            "source_build": pin(args.build),
            "commit": resolved,
        },
    )
    undeclared = (set(plan["cases_with_changed_objects"]) | set(plan["cases_with_changed_linked_workers"])) - expected
    require(
        not undeclared,
        f"Undeclared changed optimization paths in integration: {sorted(undeclared)}",
    )
    write(args.out / "plan.json", plan)


def freeze(args, sources):
    d = args.out
    base = read(d / "plan.json")
    require(
        base["kind"] == "assembly" and args.reason.strip(),
        "Explicit integration freeze required",
    )
    require(
        not (d / "freeze.json").exists() and not (d / "holdout").exists(),
        "Holdout already released",
    )
    for ref in base["retained"]:
        verify(ref)
    verify(base["source_build"])
    receipts = results(d, ["optimization-" + lane for lane in LANES])
    pop = read(sources["split"])["holdout"]
    plan = plan_core(
        args,
        sources,
        pop,
        ("holdout",),
        base["id"],
        "holdout",
        {"parent_plan": pin(d / "plan.json"), "commit": base["commit"]},
    )
    require(
        plan["compilers"] == base["compilers"] and plan["c_index"] == base["c_index"],
        "Baseline/candidate or C controls changed before holdout",
    )
    require(plan["sources"] == base["sources"], "Protocol changed before holdout")
    for r in ("A", "B"):
        # All-30 and targeted inventories may be different manifests for the same compiler.
        # The compiler binary and linked host tree stay pinned across both partitions.
        before = read(verify(base["arms"][r]))
        after = read(verify(plan["arms"][r]))
        require(
            before["host"]["sha256"] == after["host"]["sha256"],
            "Host drift before freeze",
        )
    plan["holdout_observations_before_freeze"] = 0
    plan["optimization_results"] = receipts
    plan["decision"] = args.reason
    plan["retained"] = base["retained"]
    write(d / "freeze.json", plan)


def measure(args):
    is_holdout = args.stage.startswith("holdout-")
    planning = args.out / ("freeze.json" if is_holdout else "plan.json")
    require(args.sha256 == sha(planning), "Supply exact plan/freeze fingerprint")
    plan = read(planning)
    sources = {k: verify(v) for k, v in plan["sources"].items()}
    require(args.stage in plan["stages"], "Unknown or unavailable stage")
    require(
        sources["study_runner"] == Path(__file__).resolve(),
        "Unexpected study implementation",
    )
    if is_holdout:
        require(
            plan["kind"] == "holdout"
            and plan["holdout_observations_before_freeze"] == 0,
            "Invalid common holdout release",
        )
        verify(plan["parent_plan"])
        for rec in plan["optimization_results"].values():
            for item in rec.values():
                verify(item)
    if args.stage.startswith("confirm-"):
        results(args.out, ["screen-" + lane for lane in PRIMARY])
    shared = runpy.run_path(str(sources["runner"]))
    shared["measure_stage"](
        SimpleNamespace(
            action=args.action,
            out=args.out,
            stage=args.stage,
            plan_sha256=args.sha256,
            save_process_output=True,
        ),
        plan,
        sources,
    )


def report(args):
    render = runpy.run_path(str(HERE / "report-polybench-boundaries.py"))["markdown"]
    print("\n".join(render(args.out)))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    actions = p.add_subparsers(required=True, dest="action")

    def resolve(x):
        return Path(x).resolve()

    for name in (
        "declare",
        "plan-component",
        "retain",
        "plan-assembly",
        "freeze",
        "run",
        "verify",
        "report",
    ):
        sub = actions.add_parser(name)
        sub.add_argument("--out", type=resolve, required=True)
        if name in ("declare", "plan-component", "plan-assembly", "freeze"):
            sub.add_argument("--repo", type=resolve, required=True)
            sub.add_argument("--campaign", type=resolve, required=True)
        if name in ("plan-component", "plan-assembly", "freeze"):
            for role in ("a", "b", "c"):
                sub.add_argument("--" + role, type=resolve, required=True)
        if name in ("declare", "plan-assembly"):
            sub.add_argument("--name", required=True)
        if name in ("declare", "retain", "plan-assembly", "freeze"):
            sub.add_argument("--reason", required=True)
        if name in ("declare", "retain"):
            sub.add_argument("--evidence", type=resolve, action="append", required=True)
        if name == "declare":
            sub.add_argument("--case", action="append", required=True)
        if name == "plan-assembly":
            sub.add_argument("--retained", type=resolve, action="append", required=True)
            sub.add_argument("--build", type=resolve, required=True)
        if name in ("run", "verify"):
            sub.add_argument("--stage", required=True)
            sub.add_argument("--sha256", required=True)
    args = p.parse_args()
    if args.action in ("run", "verify"):
        measure(args)
    elif args.action == "report":
        report(args)
    elif args.action == "retain":
        retain(args)
    else:
        sources = source_paths(args.repo, args.campaign)
        {
            "declare": declare,
            "plan-component": component,
            "plan-assembly": assembly,
            "freeze": freeze,
        }[args.action](args, sources)
        receipt = (
            args.out
            / {
                "declare": "intent.json",
                "plan-component": "plan.json",
                "plan-assembly": "plan.json",
                "freeze": "freeze.json",
            }[args.action]
        )
        print(receipt, sha(receipt))


if __name__ == "__main__":
    main()
