#!/usr/bin/env python3
"""Generate PolyBench state from formal, integration and component receipts."""
import argparse
import hashlib
import json
from pathlib import Path

FIXTURE = Path(__file__).resolve().parents[1] / "hosts/gpu/tests/fixtures/polybench"


def read(path):
    return json.loads(path.read_text())


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def reference(fixture, path):
    return {"path": str(path.relative_to(fixture)), "sha256": digest(path)}


def pinned(fixture, entry):
    path = fixture / entry["path"]
    if digest(path) != entry["sha256"]:
        raise ValueError(f"changed PolyBench receipt {entry['path']}")
    return read(path)


def formal(fixture, index, progress, decision):
    prefix = f"round-{index:02}"
    for name, expected in (("frozen", progress["freeze_sha256"]),
                           ("optimization", progress["optimization_receipt_sha256"]),
                           ("holdout", progress["holdout_receipt_sha256"])):
        if digest(fixture / f"{prefix}-{name}.json") != expected:
            raise ValueError(f"{prefix} disagrees with formal {name} receipt")
    if read(fixture / f"{prefix}-progress.json") != progress:
        raise ValueError(f"{prefix} progress disagrees with formal history")
    audit = fixture / f"{prefix}-audit.json"
    candidate = progress["candidate"]
    if audit.exists():
        evidence = read(audit)
        if (evidence["complete"] is not True or evidence["compiler_fingerprint"] != candidate["compiler_fingerprint"]
                or evidence["driver_sha256"] != candidate["driver_sha256"]):
            raise ValueError(f"{prefix} audit disagrees with the formal candidate")
    return {"history_index": index, **{key: candidate[key] for key in (
                "label", "source_commit", "compiler_fingerprint", "driver_sha256")},
            "progress": reference(fixture, fixture / f"{prefix}-progress.json"),
            "optimization": reference(fixture, fixture / f"{prefix}-optimization.json"),
            "holdout_reporting": reference(fixture, fixture / f"{prefix}-holdout.json"),
            "audit": reference(fixture, audit) if audit.exists() else None,
            "classification": decision.get("selection_outcome", decision["run_outcome"]),
            "promoted": decision["performance_gate"] == "accepted",
            "mech_over_c_geomean": decision["scores"]}


def integration(fixture):
    decisions = []
    for path in fixture.glob("*-integration-foundation.json"):
        row = read(path)
        candidate = pinned(fixture, row["freeze"])
        qualification = pinned(fixture, row["qualification"])
        identities = {key: candidate[key] for key in ("compiler_fingerprint", "driver_sha256")}
        if (row["schema"] != "mech.polybench.integration-foundation.v1"
                or row["disposition"] not in ("accepted", "retain_qualified")
                or qualification["complete"] is not True
                or any(qualification[key] != value for key, value in identities.items())):
            raise ValueError(f"unqualified integration foundation {path.name}")
        if row.get("formal_audit"):
            audit = pinned(fixture, row["formal_audit"])
            if any(audit[key] != value for key, value in identities.items()):
                raise ValueError(f"inconsistent audit in {path.name}")
        decisions.append((candidate["created_at"], path.name, row, candidate))
    _, name, row, candidate = max(decisions, key=lambda x: x[:2])
    return {"receipt": reference(fixture, fixture / name), "history_index": row.get("history_index"),
            "disposition": row["disposition"], "reason": row["reason"], "qualification": row["qualification"],
            **{key: candidate[key] for key in ("label", "source_commit", "compiler_fingerprint", "driver_sha256")}}


def component_catalog(fixture, history, decisions):
    ledger_path = fixture / "component-retention-ledger.json"
    catalog = {}
    entries = read(ledger_path)["entries"]
    for entry in entries:
        if "result" not in entry:
            catalog[entry["campaign_id"]] = {"campaign_id": entry["campaign_id"],
                "result": reference(fixture, fixture / entry["results"]),
                "local_timing": entry["classification"], "integration": entry["integration"],
                "disposition": "retain_supported_component", "production_promoted": entry["production_promoted"]}
            continue
        result = pinned(fixture, entry["result"])
        stats = result["statistics"]
        if (entry["campaign_id"] != result["campaign_id"] or entry["component_id"] != stats["component_id"]
                or any(entry[key] != stats[key] for key in (
                    "qualification", "local_timing", "integration", "disposition", "production_promoted"))):
            raise ValueError("component ledger disagrees with the result")
        item = {"campaign_id": entry["campaign_id"], "result": entry["result"],
                "component_id": entry["component_id"], "foundation": entry["foundation"],
                **{key: entry[key] for key in ("qualification", "local_timing", "integration",
                                              "disposition", "production_promoted")}}
        catalog[entry["campaign_id"]] = item
    for progress, decision in zip(history, decisions):
        handoff = progress["candidate"].get("component_selection", {})
        if handoff.get("schema") != "mech.polybench.component-result.v2":
            continue
        keys = [item for item in catalog if item == handoff["campaign_id"]
                or catalog[item]["result"]["path"] in handoff["local_results"]]
        formal = {"history_index": decision["history_index"], "classification": decision["selection_outcome"],
                  "promoted": decision["performance_gate"] == "accepted"}
        for key in keys:
            catalog[key].setdefault("formal_evaluations", []).append(formal)
            catalog[key]["production_promoted"] |= formal["promoted"]
    return reference(fixture, ledger_path), catalog, entries[-1]


def latest_broad(fixture):
    matched = []
    for path in (fixture / "training-experiments").glob("*-screen.json"):
        report = read(path)
        complete = report.get("complete")
        if (isinstance(complete, dict) and complete.get("completed_at")
                and report.get("holdout_observations") == 0 and "raw_observations" in report):
            matched.append((complete["completed_at"], path.name, path, report))
    completed_at, _, path, report = max(matched, key=lambda row: row[:2])
    return {"result": reference(fixture, path), "completed_at": completed_at,
            "observations": report["raw_observations"], "selected": bool(report.get("selected_optimization_arm"))}


def margins(receipt):
    return sorted([{"case": name, "mech_over_c": row["comparisons"]["kernel"]["median_mech_over_c"]}
                   for name, row in receipt["runs"].items()], key=lambda row: -row["mech_over_c"])


def generate(fixture):
    history_path = fixture / "performance-history.json"
    history = read(history_path)["entries"]
    acceptance = read(fixture / "performance-acceptance.json")
    if (acceptance["history_sha256"] != digest(history_path) or len(acceptance["entries"]) != len(history)):
        raise ValueError("record formal acceptance before generating state")
    accepted_index = acceptance["accepted_history_index"]
    accepted = formal(fixture, accepted_index, history[accepted_index], acceptance["entries"][accepted_index])
    formal_index = len(history) - 1
    latest_formal = formal(fixture, formal_index, history[-1], acceptance["entries"][-1])
    working = integration(fixture)
    ledger, components, last = component_catalog(fixture, history, acceptance["entries"])
    broad = latest_broad(fixture)
    latest_component = components[last["campaign_id"]]
    latest_local_result = pinned(fixture, latest_component["result"])
    use_component = latest_local_result["created_at"] >= broad["completed_at"]
    experiment = ({"result": latest_component["result"], "observations": last["performance_observations"],
                   "selected": latest_local_result["statistics"]["selected_for_formal"], "kind": "component"}
                  if use_component else {**broad, "kind": "broad_screen"})
    working_index = working["history_index"]
    working_receipt = (pinned(fixture, latest_formal["optimization"]) if working_index == formal_index else
                       read(fixture / f"round-{working_index:02}-optimization.json") if working_index is not None else None)
    return {"schema": "mech.polybench.optimization-target-state.v3",
            "policy": "optimization-target-policy-v11.json",
            "selection_policy": "performance-selection-policy-v6.json",
            "measurement_controls": "optimization-confirmation-v2.json",
            "holdout_used_for_target_selection": False,
            "accepted": accepted, "integration": working, "latest_formal": latest_formal,
            "experiment": experiment, "latest_broad_screen": broad, "latest_component": latest_component,
            "component_ledger": ledger, "components": components,
            "accepted_history_index": accepted_index, "accepted_source_commit": accepted["source_commit"],
            "accepted_compiler_fingerprint": accepted["compiler_fingerprint"],
            "accepted_driver_sha256": accepted["driver_sha256"],
            "accepted_optimization_receipt": accepted["optimization"]["path"],
            "accepted_optimization_receipt_sha256": accepted["optimization"]["sha256"],
            "working_compiler_fingerprint": working["compiler_fingerprint"],
            "latest_formal_audit": latest_formal["audit"]["path"] if latest_formal["audit"] else None,
            "latest_experiment": experiment["result"]["path"],
            "latest_experiment_selected": experiment["selected"], "new_performance_observations": experiment["observations"],
            "remaining_cases_by_margin": margins(pinned(fixture, accepted["optimization"])),
            "working_cases_by_margin": margins(working_receipt) if working_receipt else None}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=FIXTURE / "optimization-target-state.json")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    state = generate(FIXTURE)
    data = json.dumps(state, indent=2, allow_nan=False) + "\n"
    if args.check:
        if args.output.read_text() != data:
            raise ValueError("PolyBench target state is stale")
    else:
        args.output.write_text(data)


if __name__ == "__main__":
    main()
