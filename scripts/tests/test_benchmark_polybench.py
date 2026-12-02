import importlib.util
import json
from pathlib import Path
import unittest
import subprocess
import tempfile
from unittest.mock import patch


SCRIPT = Path(__file__).resolve().parents[1] / "benchmark-polybench.py"
SPEC = importlib.util.spec_from_file_location("benchmark_polybench", SCRIPT)
BENCHMARK = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BENCHMARK)


class BenchmarkPolybenchTests(unittest.TestCase):
    def test_driver_execution_labels_are_preserved_without_inventing_old_control_labels(self):
        response = {"status": "ok", "values": [1], "samples_seconds": [1]}
        for labels in ({}, BENCHMARK.MANAGED_EXECUTION):
            process = subprocess.CompletedProcess([], 0, stdout=json.dumps(response | labels), stderr="")
            with patch.object(BENCHMARK.subprocess, "run", return_value=process):
                observation = BENCHMARK.execute(["synthetic"], [1], expected_contract="managed-checked")
            self.assertEqual({key: observation[key] for key in BENCHMARK.MANAGED_EXECUTION
                              if key in observation}, labels)
        for change in ({"execution_contract": "compact-whole-program-diagnostic"},
                       {"timed_entry": "regional_numeric_entry"}, {"bare_kernel_qualified": True}):
            process = subprocess.CompletedProcess([], 0, stdout=json.dumps(response | change), stderr="")
            with patch.object(BENCHMARK.subprocess, "run", return_value=process):
                with self.assertRaisesRegex(ValueError, "driver execution contract differs"):
                    BENCHMARK.execute(["synthetic"], [1], expected_contract="managed-checked")

    def test_new_receipt_labels_propagate_and_unlabeled_replay_shape_is_unchanged(self):
        self.assertEqual(BENCHMARK.shared_execution_labels({}, {}), {})
        labels = BENCHMARK.MANAGED_EXECUTION
        self.assertEqual(BENCHMARK.shared_execution_labels(dict(labels), dict(labels)), labels)
        for left, right in ((labels, {}), ({}, labels),
                            (labels, labels | {"execution_contract": "compact-whole-program-diagnostic"})):
            with self.assertRaisesRegex(ValueError, "matching managed execution labels"):
                BENCHMARK.shared_execution_labels(left, right)

    def test_aggregate_weights_kernels_equally_and_keeps_regressions(self):
        # Two radically different runtime scales must not let the large case
        # dominate the primary geometric mean. One kernel really regresses.
        def run(mech, c, reference):
            return {"comparisons": {
                "kernel": {"mech": {"median_seconds": mech}, "c": {"median_seconds": c},
                           "reference": {"median_seconds": reference},
                           "median_mech_over_c": mech / c},
                "fresh": {"median_mech_over_c": mech / (2 * c)},
            }}
        runs = {"small": run(0.002, 0.004, 0.001), "large": run(1, 0.125, 8)}
        baseline = {"runs": {
            "small-mini": {"comparisons": {"kernel": {"mech": {"median_seconds": 0.001}}}},
            "large-mini": {"comparisons": {"kernel": {"mech": {"median_seconds": 8}}}},
        }}
        result = BENCHMARK.aggregate(["small", "large"], runs, baseline)
        self.assertAlmostEqual(result["geomean_speedup_from_recorded_baseline"], 2)
        self.assertAlmostEqual(result["geomean_speedup_from_contemporaneous_baseline"], 2)
        self.assertAlmostEqual(result["geomean_mech_over_c_kernel"], 2)
        self.assertAlmostEqual(result["geomean_mech_over_c_fresh"], 1)
        self.assertEqual(result["minimum_speedup"], 0.5)
        self.assertEqual(result["regressions_over_five_percent"], 1)
        self.assertEqual(result["faster_than_c_kernel"], 1)
        self.assertEqual(result["worst_mech_over_c_kernel"], 8)
        self.assertAlmostEqual(result["sum_mech_median_seconds"], 1.002)
        with self.assertRaises(KeyError):
            BENCHMARK.aggregate(["small", "large", "missing"], runs, baseline)

    def test_component_source_fingerprint_uses_its_separate_worktree(self):
        with tempfile.TemporaryDirectory() as directory:
            roots = [Path(directory) / name for name in ("active", "component")]
            for index, root in enumerate(roots):
                root.mkdir()
                subprocess.run(["git", "init", "-q", str(root)], check=True)
                (root / "Cargo.toml").write_text(f'[package]\nname="source{index}"\n')
            with patch.object(BENCHMARK, "ROOT", roots[0]):
                active = BENCHMARK.compiler_fingerprint()
                component = BENCHMARK.compiler_fingerprint(roots[1])
                self.assertNotEqual(active, component)
                self.assertEqual(active, BENCHMARK.compiler_fingerprint(roots[0]))
                (roots[1] / "Cargo.toml").write_text("changed source")
                self.assertNotEqual(component, BENCHMARK.compiler_fingerprint(roots[1]))
                self.assertEqual(active, BENCHMARK.compiler_fingerprint())

    def test_validation_rejects_nonfinite_wrong_length_and_wrong_values(self):
        for actual, expected in [
            ([float("nan")], [0]), ([float("inf")], [float("inf")]),
            (["NaN"], [0]), ([1], [1, 2]), ([1.01], [1]),
        ]:
            with self.subTest(actual=actual, expected=expected):
                with self.assertRaises(ValueError):
                    BENCHMARK.validate(actual, expected)
        self.assertEqual(BENCHMARK.validate([-0.0, 1 + 1e-11], [0.0, 1])["count"], 2)

    def test_goal_requires_complete_holdout_and_strictly_beating_c(self):
        def score(value, count=15, objective=None):
            return BENCHMARK.goal_score({"holdout": {
                "count": count, "geomean_mech_over_c_kernel": value,
                "sum_mech_median_seconds": 1.634172837}}, objective)
        self.assertFalse(score(1610.2738988969445)["achieved"])
        self.assertFalse(score(1.0)["achieved"])
        self.assertTrue(score(0.999)["achieved"])
        self.assertEqual(score(2.0)["value"], 2.0)
        self.assertFalse(score(2.0)["objective_frozen_with_candidate"])
        objective = BENCHMARK.digest(BENCHMARK.FIXTURE / "optimization-objective.json")
        self.assertTrue(score(2.0, objective=objective)["objective_frozen_with_candidate"])
        with self.assertRaises(ValueError):
            score(2.0, objective="changed objective")
        for value, count in [(1, 14), (0, 15), (float("nan"), 15)]:
            with self.assertRaises(ValueError):
                score(value, count)

    def test_frozen_split_covers_all_sources_once_with_verified_hashes(self):
        spec, cases = BENCHMARK.protocol()
        self.assertEqual(set(spec["optimization"]) | set(spec["holdout"]), set(cases))
        self.assertFalse(set(spec["optimization"]) & set(spec["holdout"]))
        for group in [("2mm", "3mm"), ("correlation", "covariance"),
                      ("lu", "ludcmp"), ("syrk", "syr2k"), ("jacobi-1d", "jacobi-2d")]:
            self.assertTrue(any(set(group) <= set(spec[partition])
                                for partition in ("optimization", "holdout")))


if __name__ == "__main__":
    unittest.main()
