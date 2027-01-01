import copy
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "record-polybench-acceptance.py"
SPEC = importlib.util.spec_from_file_location("polybench_acceptance", SCRIPT)
ACCEPTANCE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ACCEPTANCE)


def entry(label, optimization, holdout, count=15):
    return {"candidate": {"label": label, "source_commit": label}, "aggregates": {
        p: {"count": count, ACCEPTANCE.METRIC: value}
        for p, value in [("optimization", optimization), ("holdout", holdout)]}}


class PolybenchAcceptanceTests(unittest.TestCase):
    def test_failed_and_mixed_runs_never_replace_the_accepted_comparator(self):
        rows = [entry("19", 39.05, 84.28), entry("20", 33.21, 86.62),
                entry("21", 35.08, 116.81), entry("22", 31.63, 68.48)]
        decisions = ACCEPTANCE.classify(rows)
        self.assertEqual([d["performance_gate"] for d in decisions],
                         ["accepted", "not_promoted", "not_promoted", "accepted"])
        self.assertEqual(decisions[2]["run_outcome"], "failed_both_regressed")
        self.assertEqual(decisions[3]["compared_to_accepted_index"], 0)
        # A recovery versus a failed run still loses to the accepted holdout.
        recovery = ACCEPTANCE.classify(rows[:3] + [entry("recovery", 30, 90)])[-1]
        self.assertEqual(recovery["run_outcome"], "improved_both")
        self.assertEqual(recovery["performance_gate"], "not_promoted")

    def test_ties_and_incomplete_or_nonfinite_scores_cannot_pass(self):
        baseline = entry("start", 100, 100)
        for pair in [(99, 100), (100, 99), (100, 100), (101, 99)]:
            self.assertEqual(ACCEPTANCE.classify([baseline, entry("next", *pair)])[-1]
                             ["performance_gate"], "not_promoted")
        for bad in [entry("bad", float("nan"), 90), entry("bad", 90, float("inf")),
                    entry("bad", 0, 90), entry("bad", 90, 90, count=14)]:
            with self.assertRaises(ValueError):
                ACCEPTANCE.classify([baseline, bad])

    def test_record_is_append_only_and_detects_stale_or_changed_history(self):
        with tempfile.TemporaryDirectory() as temp:
            history, output = Path(temp) / "history.json", Path(temp) / "acceptance.json"
            rows = json.loads((ACCEPTANCE.FIXTURE / "performance-history.json").read_text())["entries"][:ACCEPTANCE.FIRST_FRESH_REPORT]
            accepted = rows[70]["candidate"]
            def prospective(label, point, interval, optimization=100, holdout=100):
                row = entry(label, optimization, holdout)
                policy_sha = ACCEPTANCE.hashlib.sha256(ACCEPTANCE.MATCHED_AMENDMENT_PATH.read_bytes()).hexdigest()
                protocol_sha = ACCEPTANCE.MATCHED_AMENDMENT["confirmation_protocol_sha256"]
                row["candidate"].update(compiler_fingerprint=label, driver_sha256=label,
                                        selection_policy_sha256=policy_sha,
                                        confirmation_protocol_sha256=protocol_sha)
                row["confirmation"] = {
                    "incumbent": {"history_index": 70, **{k: accepted[k] for k in
                                   ("label", "compiler_fingerprint", "driver_sha256")}},
                    "partition": "optimization", "count": 15, "samples_per_actor_case": 5,
                    "optimization_observations": 525, "holdout_used": False,
                    "uncertainty": ACCEPTANCE.CONFIRMATION_PROTOCOL["uncertainty"],
                    "geomean_incumbent_over_candidate_kernel": point, "interval": interval,
                    "classification": ACCEPTANCE.CONTROLS.classification(interval),
                    "selection_policy_sha256": policy_sha, "confirmation_protocol_sha256": protocol_sha}
                row["candidate"].update(reporting_protocol_sha256=ACCEPTANCE.REPORTING_DIGEST,
                                        report_only=False, incumbent=row["confirmation"]["incumbent"])
                row["freeze_sha256"] = "synthetic-freeze"
                row["matched_comparisons"] = {}
                for part, value in (("optimization", optimization), ("holdout", holdout)):
                    row["aggregates"][part]["total_mech_over_c_kernel"] = value
                    effect = point if part == "optimization" else 0.5
                    change = {"previous_mech_over_c": value * effect, "new_mech_over_c": value,
                              "speedup_percent": 100 * (effect - 1)}
                    row["matched_comparisons"][part] = {
                        "partition": part, "count": 15, "freeze_sha256": "synthetic-freeze",
                        "incumbent": row["candidate"]["incumbent"], "candidate_driver_sha256": label,
                        "reporting_protocol_sha256": ACCEPTANCE.REPORTING_DIGEST,
                        "total_runtime": change, "equal_weight_geometric_mean": change,
                    }
                return row
            def save():
                history.write_text(json.dumps({"schema": "mech.polybench.performance-history.v1", "entries": rows}))
            save()
            original_bytes = history.read_bytes()
            first = ACCEPTANCE.record(history, output)
            original_ledger_bytes = output.read_bytes()
            self.assertEqual(ACCEPTANCE.record(history, output, check=True), first)
            self.assertEqual(history.read_bytes(), original_bytes)
            self.assertEqual(output.read_bytes(), original_ledger_bytes)
            rows.append(prospective("inconclusive", 1.01, [0.99, 1.03], optimization=1, holdout=1)); save()
            with self.assertRaisesRegex(ValueError, "stale"):
                ACCEPTANCE.record(history, output, check=True)
            second = ACCEPTANCE.record(history, output)
            self.assertEqual(second["entries"][:-1], first["entries"])
            self.assertEqual(second["accepted_history_index"], 70)
            self.assertEqual(second["entries"][-1]["selection_outcome"], "inconclusive")
            gate = subprocess.run([sys.executable, str(SCRIPT), "--history", str(history),
                                   "--output", str(output), "--check", "--require-latest-accepted"],
                                  capture_output=True, text=True)
            self.assertEqual(gate.returncode, 1)
            rows.append(prospective("confirmed", 1.1, [1.05, 1.15])); save()
            third = ACCEPTANCE.record(history, output)
            self.assertEqual(third["accepted_history_index"], len(rows) - 1)
            # Confirmation decides even if historical C and holdout clocks rise.
            self.assertEqual(third["entries"][-1]["performance_gate"], "accepted")
            self.assertEqual(third["entries"][-1]["run_outcome"], "mixed_or_tied")
            self.assertEqual(third["entries"][-1]["run_outcome_metric"], "total_mech_over_c_kernel")
            last_report = rows[-1].pop("matched_comparisons")
            with self.assertRaisesRegex(ValueError, "fresh comparison"):
                ACCEPTANCE.classify(rows)
            rows[-1]["matched_comparisons"] = last_report
            rows[0]["aggregates"]["holdout"][ACCEPTANCE.METRIC] *= 1.01; save()
            with self.assertRaisesRegex(ValueError, "changed"):
                ACCEPTANCE.record(history, output)
            self.assertEqual(output.read_text(), json.dumps(third, indent=2) + "\n")

    def test_current_history_and_all_seventy_one_decisions_are_unchanged(self):
        history = json.loads((ACCEPTANCE.FIXTURE / "performance-history.json").read_text())
        prior = ACCEPTANCE.preserved_ledger(ACCEPTANCE.MATCHED_AMENDMENT)
        self.assertEqual(ACCEPTANCE.classify(history["entries"][:71]), prior["entries"])
        ledger = ACCEPTANCE.record(ACCEPTANCE.FIXTURE / "performance-history.json",
                                   ACCEPTANCE.FIXTURE / "performance-acceptance.json", check=True)
        self.assertEqual(ledger["accepted_history_index"], ledger["entries"][-1]["accepted_index_after_run"])
        self.assertEqual(ledger["entries"][:ACCEPTANCE.FIRST_MATCHED], prior["entries"])


    def test_prospective_promotion_uses_only_the_720_decision_observations(self):
        fixture = ACCEPTANCE.FIXTURE
        history = json.loads((fixture / "performance-history.json").read_text())["entries"]
        past = history[:ACCEPTANCE.FIRST_PROSPECTIVE]
        candidate = copy.deepcopy(past[-1])
        protocol = ACCEPTANCE.PROSPECTIVE_PROTOCOL
        amendment = ACCEPTANCE.PROSPECTIVE_AMENDMENT
        split = json.loads((fixture / "optimization-protocol.json").read_text())
        frozen = candidate["candidate"]
        frozen.update(ACCEPTANCE.CONTROLS.frozen_schedule(split, protocol))
        frozen.update(schema="mech.polybench.frozen-candidate.v4", label="synthetic-24-block-campaign",
                      control_module_sha256=amendment["control_module_sha256"],
                      selection_policy_sha256=ACCEPTANCE.hashlib.sha256(
                          ACCEPTANCE.PROSPECTIVE_AMENDMENT_PATH.read_bytes()).hexdigest(),
                      confirmation_protocol_sha256=amendment["confirmation_protocol_sha256"])
        confirmation = candidate["confirmation"]
        del confirmation["samples_per_actor_case"]
        confirmation.update(schema=ACCEPTANCE.CONTROLS.CONFIRMATION_V2,
                            decision_observations=720, reporting_observations=375,
                            decision_blocks_per_case=24, reporting_blocks_per_case=5,
                            optimization_observations=1095, uncertainty=protocol["uncertainty"],
                            interval=[1.001, 1.04], classification="supported_improvement",
                            selection_policy_sha256=frozen["selection_policy_sha256"],
                            confirmation_protocol_sha256=frozen["confirmation_protocol_sha256"])
        self.assertLess(candidate["matched_comparisons"]["holdout"]["equal_weight_geometric_mean"]["speedup_percent"], 0)
        decision = ACCEPTANCE.classify(past + [candidate])[-1]
        self.assertEqual(decision["performance_gate"], "accepted")
        self.assertEqual(decision["selection_policy"], "matched-confirmation-v6")
        self.assertEqual(decision["confirmation_observations"]["total"],
                         {"decision": 720, "reporting": 900, "total": 1620})
        confirmation["decision_observations"] = 150
        with self.assertRaisesRegex(ValueError, "predeclared fixed campaign"):
            ACCEPTANCE.classify(past + [candidate])


if __name__ == "__main__":
    unittest.main()
