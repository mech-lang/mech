#!/usr/bin/env python3
"""Record performance acceptance separately from immutable PolyBench measurements.

Run after benchmark-polybench.py summarize. Correctness qualification and source
freezing remain prerequisites. From round47, only optimization selects/promotes;
holdout remains a separately reported generalization measurement. From round71,
independent fixed-budget matched confirmation selects the champion.
"""
import argparse
import datetime
import hashlib
import gzip
import json
import importlib.util
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "hosts/gpu/tests/fixtures/polybench"
SCHEMA = "mech.polybench.performance-acceptance.v3"
PARTITIONS = ("optimization", "holdout")
METRIC = "geomean_mech_over_c_kernel"
AMENDMENT_PATH = FIXTURE / "performance-selection-policy-v4.json"
AMENDMENT = json.loads(AMENDMENT_PATH.read_text())
MATCHED_AMENDMENT_PATH = FIXTURE / "performance-selection-policy-v5.json"
MATCHED_AMENDMENT = json.loads(MATCHED_AMENDMENT_PATH.read_text())
POLICY = MATCHED_AMENDMENT["policy"]
REPORTING_PATH = FIXTURE / "fresh-baseline-reporting-v1.json"
REPORTING_DIGEST = hashlib.sha256(REPORTING_PATH.read_bytes()).hexdigest()
FIRST_FRESH_REPORT = json.loads(REPORTING_PATH.read_text())["effective_from_history_index"]
FIRST_MATCHED = MATCHED_AMENDMENT["effective_from_history_index"]
assert FIRST_MATCHED == 71
CONTROL_MODULE = Path(__file__).with_name("polybench_confirmation.py")
CONTROL_SPEC = importlib.util.spec_from_file_location("polybench_confirmation", CONTROL_MODULE)
CONTROLS = importlib.util.module_from_spec(CONTROL_SPEC)
CONTROL_SPEC.loader.exec_module(CONTROLS)
CONFIRMATION_PROTOCOL = json.loads((FIXTURE / MATCHED_AMENDMENT["confirmation_protocol"]).read_text())
PROSPECTIVE_AMENDMENT_PATH = FIXTURE / "performance-selection-policy-v6.json"
PROSPECTIVE_AMENDMENT = json.loads(PROSPECTIVE_AMENDMENT_PATH.read_text())
PROSPECTIVE_PROTOCOL_PATH = FIXTURE / PROSPECTIVE_AMENDMENT["confirmation_protocol"]
PROSPECTIVE_PROTOCOL = json.loads(PROSPECTIVE_PROTOCOL_PATH.read_text())
FIRST_PROSPECTIVE = PROSPECTIVE_AMENDMENT["effective_from_history_index"]
FIRST_OPTIMIZATION_ONLY = AMENDMENT["effective_from_history_index"]
assert FIRST_OPTIMIZATION_ONLY == 47



def fingerprint(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, allow_nan=False).encode()).hexdigest()


def scores(entry):
    result = {}
    for partition in PARTITIONS:
        group = entry["aggregates"][partition]
        value = group[METRIC]
        if group["count"] != 15 or not isinstance(value, (float, int)) or not math.isfinite(value) or value <= 0:
            raise ValueError("acceptance requires fifteen finite positive scores per partition")
        result[partition] = value
    return result


def comparison(current, reference):
    if all(current[p] < reference[p] for p in PARTITIONS):
        return "improved_both"
    if all(current[p] > reference[p] for p in PARTITIONS):
        return "failed_both_regressed"
    return "mixed_or_tied"


def fresh_scores(entry, confirmation):
    reports = entry.get("matched_comparisons", {})
    frozen = entry["candidate"]
    if (frozen.get("reporting_protocol_sha256") != REPORTING_DIGEST
            or frozen.get("report_only") is not False or set(reports) != set(PARTITIONS)):
        raise ValueError("formal reporting requires a fresh comparison for both partitions")
    previous_totals, new_totals, multipliers = {}, {}, {}
    for partition in PARTITIONS:
        report = reports[partition]
        if (report["partition"] != partition or report["count"] != 15
                or report["freeze_sha256"] != entry["freeze_sha256"]
                or report["reporting_protocol_sha256"] != REPORTING_DIGEST
                or report["incumbent"] != confirmation["incumbent"]
                or report["incumbent"] != frozen["incumbent"]
                or report["candidate_driver_sha256"] != frozen["driver_sha256"]):
            raise ValueError("fresh ratio report does not identify the frozen pair")
        for key, metric in (("total_runtime", "total_mech_over_c_kernel"),
                            ("equal_weight_geometric_mean", METRIC)):
            row = report[key]
            previous, current = row["previous_mech_over_c"], row["new_mech_over_c"]
            if (not all(math.isfinite(v) and v > 0 for v in (previous, current))
                    or not math.isclose(current, entry["aggregates"][partition][metric])
                    or not math.isclose(row["speedup_percent"], 100 * (previous / current - 1), abs_tol=1e-10)):
                raise ValueError("fresh ratio report disagrees with the measured aggregate")
        total = report["total_runtime"]
        previous_totals[partition], new_totals[partition] = total["previous_mech_over_c"], total["new_mech_over_c"]
        geom = report["equal_weight_geometric_mean"]
        multipliers[partition] = geom["new_mech_over_c"] / geom["previous_mech_over_c"]
    if not math.isclose(1 / multipliers["optimization"], confirmation["geomean_incumbent_over_candidate_kernel"]):
        raise ValueError("fresh optimization effect differs from the paired confirmation")
    return previous_totals, new_totals, multipliers


def classify(entries):
    if not entries:
        raise ValueError("performance history is empty")
    accepted = previous = None
    accepted_index = 0
    labels = set()
    decisions = []
    for index, entry in enumerate(entries):
        label = entry["candidate"]["label"]
        if label in labels:
            raise ValueError("duplicate candidate label")
        labels.add(label)
        current = scores(entry)
        optimization_only = index >= FIRST_OPTIMIZATION_ONLY
        promoted = accepted is None or (
            current["optimization"] < accepted["optimization"] if optimization_only
            else comparison(current, accepted) == "improved_both"
        )
        matched = index >= FIRST_MATCHED
        prospective = index >= FIRST_PROSPECTIVE
        confirmation = entry.get("confirmation")
        candidate = entry["candidate"]
        control_protocol = PROSPECTIVE_PROTOCOL if prospective else CONFIRMATION_PROTOCOL
        amendment = PROSPECTIVE_AMENDMENT if prospective else MATCHED_AMENDMENT
        amendment_path = PROSPECTIVE_AMENDMENT_PATH if prospective else MATCHED_AMENDMENT_PATH
        if prospective:
            spec = json.loads((FIXTURE / "optimization-protocol.json").read_text())
            schedule = CONTROLS.frozen_schedule(spec, control_protocol)
            if (candidate.get("schema") != "mech.polybench.frozen-candidate.v4"
                    or candidate.get("control_module_sha256") != amendment["control_module_sha256"]
                    or hashlib.sha256(PROSPECTIVE_PROTOCOL_PATH.read_bytes()).hexdigest()
                    != amendment["confirmation_protocol_sha256"]
                    or any(candidate.get(key) != value for key, value in schedule.items())):
                raise ValueError("candidate did not freeze the prospective matched schedule")
        if matched:
            if (candidate.get("selection_policy_sha256")
                    != hashlib.sha256(amendment_path.read_bytes()).hexdigest()
                    or candidate.get("confirmation_protocol_sha256")
                    != amendment["confirmation_protocol_sha256"]):
                raise ValueError("candidate did not freeze the prospective confirmation policy")
            if confirmation is not None and (
                    confirmation.get("selection_policy_sha256") != entry["candidate"]["selection_policy_sha256"]
                    or confirmation.get("confirmation_protocol_sha256")
                    != entry["candidate"]["confirmation_protocol_sha256"]):
                raise ValueError("confirmation policy differs from the frozen candidate")
            promoted = CONTROLS.require_supported_confirmation(
                confirmation, accepted_index, entries[accepted_index]["candidate"], control_protocol)
        decision = {
            "history_index": index,
            "label": label,
            "source_commit": entry["candidate"]["source_commit"],
            "history_entry_sha256": fingerprint(entry),
            "scores": current,
            "previous_measured_index": index - 1 if previous is not None else None,
            "run_outcome": comparison(current, previous) if previous is not None else "baseline",
            "compared_to_accepted_index": accepted_index if accepted is not None else None,
            "multipliers_vs_accepted": {p: current[p] / accepted[p] for p in PARTITIONS} if accepted is not None else None,
            "performance_gate": "accepted" if promoted else "not_promoted",
        }
        if optimization_only:
            decision.update(
                selection_partition="optimization",
                selection_outcome="optimization_improved" if promoted else "optimization_not_improved",
                holdout_use="reported_only",
                selection_policy="optimization-only-v4",
            )
        if matched:
            decision.update(
                selection_policy="matched-confirmation-v6" if prospective else "matched-confirmation-v5",
                selection_outcome=confirmation["classification"],
                geomean_incumbent_over_candidate_kernel=confirmation["geomean_incumbent_over_candidate_kernel"],
                matched_effect_interval=confirmation["interval"],
            )
        if prospective:
            decision["confirmation_observations"] = candidate["confirmation_observations"]
        if index >= FIRST_FRESH_REPORT:
            previous_totals, new_totals, multipliers = fresh_scores(entry, confirmation)
            decision.update(
                run_outcome=comparison(new_totals, previous_totals),
                run_outcome_metric="total_mech_over_c_kernel",
                comparison_basis="incumbent and candidate measured in the same campaign",
                multipliers_vs_accepted=multipliers,
                reporting_protocol_sha256=REPORTING_DIGEST,
            )
        if promoted:
            accepted, accepted_index = current, index
        decision["accepted_index_after_run"] = accepted_index
        decisions.append(decision)
        previous = current
    return decisions


def preserved_ledger(amendment):
    archive = amendment["previous_ledger"]
    compressed = (FIXTURE / archive["path"]).read_bytes()
    raw = gzip.decompress(compressed)
    if (hashlib.sha256(compressed).hexdigest() != archive["compressed_sha256"]
            or hashlib.sha256(raw).hexdigest() != archive["sha256"]):
        raise ValueError("preserved prior acceptance ledger differs")
    return json.loads(raw)


def record(history_path, output_path, check=False):
    history_bytes = history_path.read_bytes()
    history = json.loads(history_bytes)
    if history["schema"] != "mech.polybench.performance-history.v1":
        raise ValueError("unknown performance history schema")
    decisions = classify(history["entries"])
    existing = json.loads(output_path.read_text()) if output_path.exists() else None
    amendment_sha = hashlib.sha256(MATCHED_AMENDMENT_PATH.read_bytes()).hexdigest()
    original = preserved_ledger(AMENDMENT)
    if original["entries"][47] != AMENDMENT["previous_round47_decision"]:
        raise ValueError("selection amendment differs from the original decision")
    if original["entries"][:FIRST_OPTIMIZATION_ONLY] != decisions[:FIRST_OPTIMIZATION_ONLY]:
        raise ValueError("earlier acceptance decisions changed")
    prior = preserved_ledger(MATCHED_AMENDMENT)
    if len(prior["entries"]) != FIRST_MATCHED or prior["entries"] != decisions[:FIRST_MATCHED]:
        raise ValueError("historical decisions through70 changed")
    if existing is not None and existing["schema"] == SCHEMA:
        if existing["policy"] != POLICY or existing["policy_amendment_sha256"] != amendment_sha:
            raise ValueError("acceptance policy changed; preserve the old ledger")
        old = existing["entries"]
        if old != decisions[:len(old)]:
            raise ValueError("recorded measurements or acceptance decisions changed")
        ledger = dict(existing)
    else:
        if existing is not None and existing != prior:
            raise ValueError("the migration source differs from the preserved ledger")
        ledger = dict(prior)
        ledger.update(
            schema=SCHEMA,
            policy=POLICY,
            policy_amended_at=MATCHED_AMENDMENT["adopted_at"],
            policy_amendment="performance-selection-policy-v5.json",
            policy_amendment_sha256=amendment_sha,
            previous_ledger=MATCHED_AMENDMENT["previous_ledger"],
            interpretation="All decisions through70 remain exact. From71, independent contemporaneous optimization-only confirmation decides promotion. Mech/C and holdout are reported separately; immutable historical measurements are unchanged.",
        )
    ledger.update({
        "history_sha256": hashlib.sha256(history_bytes).hexdigest(),
        "history_entries": len(decisions),
        "entries": decisions,
        "accepted_history_index": decisions[-1]["accepted_index_after_run"],
    })
    if len(decisions) > FIRST_PROSPECTIVE:
        ledger["latest_confirmation_policy"] = {"path": PROSPECTIVE_AMENDMENT_PATH.name,
            "sha256": hashlib.sha256(PROSPECTIVE_AMENDMENT_PATH.read_bytes()).hexdigest()}
    if check:
        if ledger != existing:
            raise ValueError("acceptance ledger is missing or stale; record the new run first")
    else:
        output_path.write_text(json.dumps(ledger, indent=2, allow_nan=False) + "\n")
    return ledger


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--history", type=Path, default=FIXTURE / "performance-history.json")
    parser.add_argument("--output", type=Path, default=FIXTURE / "performance-acceptance.json")
    parser.add_argument("--check", action="store_true", help="verify without writing")
    parser.add_argument("--require-latest-accepted", action="store_true", help="exit unsuccessfully when the latest run did not pass the performance gate")
    args = parser.parse_args()
    ledger = record(args.history, args.output, args.check)
    latest = ledger["entries"][-1]
    accepted = ledger["entries"][ledger["accepted_history_index"]]
    print(json.dumps({"latest": latest["label"], "run_outcome": latest["run_outcome"],
                      "performance_gate": latest["performance_gate"],
                      "selection_outcome": latest.get("selection_outcome", latest["run_outcome"]),
                      "accepted": accepted["label"], "accepted_scores": accepted["scores"]}))
    if args.require_latest_accepted and latest["performance_gate"] != "accepted":
        raise SystemExit(1)


if __name__ == "__main__":
    main()
