import copy
import importlib.util
import json
import tempfile
from pathlib import Path
import unittest

path = Path(__file__).resolve().parents[1] / "polybench_component.py"
spec = importlib.util.spec_from_file_location("component", path)
C = importlib.util.module_from_spec(spec)
spec.loader.exec_module(C)


def synthetic(a=10, b=10, c=8, other_b=10, other_c=10):
    cases = [f"case{i}" for i in range(15)]
    plan = {"campaign_id": C.CAMPAIGN_ID, "cases": cases,
            "domain": {"affected": cases[:1], "unaffected": cases[1:]},
            "schedule": C.schedule(cases), "uncertainty": {
                "method": "paired-block-percentile-bootstrap-of-geomean-of-median-ratios",
                "replicates": 64, "seed": 142158, "confidence": 0.95}}
    observations = []
    for row in plan["schedule"]:
        values = {"A": a, "B": b if row["case"] == "case0" else other_b,
                  "C": c if row["case"] == "case0" else other_c}
        observations.append({**row, "seconds": values[row["actor"]]})
    return plan, observations


class ComponentTests(unittest.TestCase):
    def test_fixed_budget_and_each_permutation_once_per_epoch(self):
        plan, rows = synthetic()
        self.assertEqual(len(rows), 810)
        self.assertEqual(C.schedule(plan["cases"]), plan["schedule"])
        for case in plan["cases"]:
            for epoch in range(3):
                orders = [tuple(row["actor"] for row in rows
                                if row["case"] == case and row["epoch"] == epoch and row["block"] == block)
                          for block in range(6)]
                self.assertEqual(len(set(orders)), 6)
                self.assertTrue(all(set(order) == set(C.ACTORS) for order in orders))

    def test_supported_component_survives_an_integration_loss(self):
        plan, rows = synthetic(other_b=11, other_c=11)
        result = C.analyze(plan, rows)
        self.assertEqual(result["classification"], "supported_component_improvement")
        self.assertTrue(result["component_retained"])
        self.assertEqual(result["integration"], "retained_integration_blocked")
        self.assertFalse(result["selected_for_formal"])
        self.assertAlmostEqual(result["groups"]["D"]["B/C"]["ratio"], 1.25)
        self.assertLess(result["groups"]["all15"]["A/C"]["ratio"], 1)
        self.assertFalse(result["production_promoted"])

    def test_individual_regressions_do_not_veto_an_aggregate_win(self):
        plan, rows = synthetic(c=1, other_c=10.2)
        result = C.analyze(plan, rows)
        self.assertTrue(result["selected_for_formal"])
        self.assertLess(result["individual"]["case1"]["ratios"]["A/C"], 1)
        self.assertEqual(result, C.analyze(plan, rows))

    def test_inconclusive_and_supported_component_regression_are_archived(self):
        for value, expected in [(10, "inconclusive"), (12, "supported_component_regression")]:
            plan, rows = synthetic(c=value)
            result = C.analyze(plan, rows)
            self.assertEqual(result["classification"], expected)
            self.assertFalse(result["component_retained"])
            self.assertFalse(result["selected_for_formal"])

    def test_missing_reordered_duplicate_nonfinite_or_changed_domain_fails(self):
        plan, rows = synthetic()
        mutations = [lambda p, r: r.pop(), lambda p, r: r.reverse(),
                     lambda p, r: r[1].update(actor=r[0]["actor"]),
                     lambda p, r: r[0].update(seconds=float("nan")),
                     lambda p, r: r[0].update(seconds=0),
                     lambda p, r: p["domain"]["unaffected"].append("case0"),
                     lambda p, r: p["schedule"][0].update(block=1)]
        for mutate in mutations:
            p, r = copy.deepcopy(plan), copy.deepcopy(rows)
            mutate(p, r)
            with self.assertRaises(ValueError):
                C.analyze(p, r)

    def test_formal_handoff_recomputes_statistics_and_rejects_changed_evidence(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            plan, rows = synthetic()
            cases = plan["cases"]
            plan.update(compiler_fingerprint="fp", actors={
                "A": {"driver_sha256": "accepted", "setting": None},
                "B": {"driver_sha256": "common", "setting": "0"},
                "C": {"driver_sha256": "common", "setting": None}})
            def save(name, value):
                p = root / name
                p.write_text(json.dumps(value))
                return {"path": str(p), "sha256": C.digest(p)}
            save("cases.json", {"cases": [{"name": name, "expected": [1]} for name in cases]})
            save("optimization-protocol.json", {"optimization": cases})
            policy = save("component-retention-policy-v1.json", {"uncertainty": plan["uncertainty"]})
            target = save("optimization-target-policy-v10.json", {})
            raw = {}
            for row in rows:
                key = (row["case"], row["actor"])
                if key not in raw:
                    stdout = save("-".join(key) + ".stdout", {
                        "status": "ok", "samples_seconds": [row["seconds"]], "values": [1], "report": "exact"})
                    stderr = save("-".join(key) + ".stderr", "")
                    raw[key] = {"stdout_path": stdout["path"], "stdout_sha256": stdout["sha256"],
                                "stderr_path": stderr["path"], "stderr_sha256": stderr["sha256"]}
                row.update(raw[key], exit_code=0, execution_report="exact")
            qualification = {key: True for key in ["passed", "source_unchanged", "baseline_native_parity",
                             "affected_domain_certified", "default_explicit_typed_equivalence",
                             "full_recurrence_physical_gate", "maintained_qualification_passed"]}
            qualification.update(compiler_fingerprint="fp", driver_sha256="common", domain=plan["domain"],
                                 execution_reports={name: "exact" for name in cases})
            result = C.analyze(plan, rows)
            receipt = {"schema": "mech.polybench.component-selection.v1", "campaign_id": C.CAMPAIGN_ID,
                       "selected_for_formal": True, "compiler_fingerprint": "fp", "driver_sha256": "common",
                       "statistics": result, "pinned_files": {
                           "plan": save("plan.json", plan), "campaign": save("campaign.json", {"complete": True, "observations": rows}),
                           "qualification": save("qualification.json", qualification),
                           "statistics": {"path": str(path), "sha256": C.digest(path)},
                           "component_policy": policy, "target_policy": target}}
            save("performance-history.json", {"entries": []})
            selected = save("selection.json", receipt)
            verified = C.verify_selection(selected["path"], "fp", "common", "accepted", root)
            self.assertEqual(verified["campaign_id"], C.CAMPAIGN_ID)
            with self.assertRaises(ValueError):
                C.verify_selection(selected["path"], "different", "common", "accepted", root)
            # Correct bytes alone do not qualify an inactive or unproved lowering.
            qualification["full_recurrence_physical_gate"] = False
            receipt["pinned_files"]["qualification"] = save("qualification.json", qualification)
            save("selection.json", receipt)
            with self.assertRaisesRegex(ValueError, "qualification"):
                C.verify_selection(selected["path"], "fp", "common", "accepted", root)
            qualification["full_recurrence_physical_gate"] = True
            receipt["pinned_files"]["qualification"] = save("qualification.json", qualification)
            save("selection.json", receipt)
            Path(rows[0]["stdout_path"]).write_text("changed")
            with self.assertRaisesRegex(ValueError, "raw process output"):
                C.verify_selection(selected["path"], "fp", "common", "accepted", root)

    def test_block_noise_moves_whole_triples_with_common_indices(self):
        plan, rows = synthetic()
        for row in rows:
            # Extreme shared block drift cancels within every complete triple.
            row["seconds"] *= 100 ** (row["block"] - 3)
        result = C.analyze(plan, rows)
        lower, upper = result["groups"]["D"]["B/C"]["interval95"]
        self.assertAlmostEqual(lower, 1.25)
        self.assertAlmostEqual(upper, 1.25)
        self.assertTrue(result["component_retained"])


    def test_v2_keeps_local_and_integration_decisions_separate(self):
        cases = [f"case{i}" for i in range(15)]
        uncertainty = {"seed": 61, "replicates": 64, "confidence": 0.95}
        for stage, names, roles in [("local", cases[:2], C.ACTORS), ("integration", cases, ("A", "C"))]:
            domain = {"affected": cases[:1], "controls": {cases[1]: "shared runtime"}}
            schedule = C.v2_schedule(names, roles)
            plan = {"campaign_id": "new-component-campaign", "component_id": "reusable-component",
                    "stage": stage, "cases": names, "domain": domain,
                    "schedule": schedule, "uncertainty": uncertainty}
            observations = [{**row, "seconds": 8 if row["actor"] == "C" else 10} for row in schedule]
            results = C.analyze_v2(plan, observations)
            self.assertEqual(len(observations), 24 * len(names) * len(roles))
            self.assertEqual(results["selected_for_formal"], stage == "integration")
            self.assertFalse(results["production_promoted"])
            if stage == "local":
                self.assertEqual(results["disposition"], "retain_supported_component")
                # A real local improvement may be overwhelmed by the common host.
                for row in observations:
                    if row["actor"] in ("B", "C"):
                        row["seconds"] *= 2
                result = C.analyze_v2(plan, observations)
                self.assertEqual(result["integration"], "integration_limited")
                self.assertEqual(result["disposition"], "retain_supported_component")
            observations.pop()
            with self.assertRaisesRegex(ValueError, "incomplete"):
                C.analyze_v2(plan, observations)


if __name__ == "__main__":
    unittest.main()
