import contextlib
import copy
import importlib.util
import io
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch


def load(name, filename):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).resolve().parents[1] / filename)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


B = load("controlled_benchmark", "benchmark-polybench.py")
C = B.CONTROLS
PROTOCOL = B.read(B.CONFIRMATION_PROTOCOL)


def synthetic_runs(factor=2, uncertain=False):
    names = [f"case{i}" for i in range(15)]
    runs = {}
    for index, name in enumerate(names):
        observations = []
        for mode in ("kernel", "fresh"):
            for pair in range(5):
                for actor in C.actor_order(["mech", "c", "reference"]
                                           + (["incumbent"] if mode == "kernel" else []), pair, index):
                    seconds = (factor if actor == "incumbent" else 1)
                    if uncertain and actor == "incumbent":
                        seconds = [0.5, 0.75, 1, 1.5, 2][pair]
                    observations.append({"actor": actor, "mode": mode, "pair": pair, "seconds": seconds})
        runs[name] = {"observations": observations}
    return names, runs


class ConfirmationTests(unittest.TestCase):
    def test_williams_blocks_balance_positions_and_ordered_neighbours(self):
        actors = ["mech", "c", "reference", "incumbent"]
        for offset in range(15):
            orders = [C.actor_order(actors, block, offset) for block in range(4)]
            for position in range(4):
                self.assertEqual({row[position] for row in orders}, set(actors))
            neighbours = [(row[i], row[i + 1]) for row in orders for i in range(3)]
            self.assertEqual(len(set(neighbours)), 12)

    def test_deterministic_effect_and_three_distinct_outcomes(self):
        protocol = copy.deepcopy(PROTOCOL)
        protocol["uncertainty"]["replicates"] = 128  # Synthetic test budget only.
        for factor, outcome in [(2, "supported_improvement"), (0.5, "supported_regression")]:
            names, runs = synthetic_runs(factor)
            result = C.analyze(names, runs, protocol)
            self.assertEqual(result["classification"], outcome)
            self.assertAlmostEqual(result["geomean_incumbent_over_candidate_kernel"], factor)
            self.assertEqual(result, C.analyze(names, runs, protocol))
        names, runs = synthetic_runs(uncertain=True)
        result = C.analyze(names, runs, protocol)
        self.assertEqual(result["classification"], "inconclusive")
        self.assertLess(result["interval"][0], 1)
        self.assertGreater(result["interval"][1], 1)

    def test_missing_duplicate_reordered_or_invalid_blocks_cannot_be_analyzed(self):
        names, original = synthetic_runs()
        for mutate in [lambda r: r["case0"]["observations"].pop(),
                       lambda r: r["case0"]["observations"].reverse(),
                       lambda r: r["case0"]["observations"][0].update(seconds=float("nan")),
                       lambda r: r["case0"]["observations"][0].update(pair=1)]:
            runs = copy.deepcopy(original)
            mutate(runs)
            with self.assertRaises(ValueError):
                C.analyze(names, runs, PROTOCOL)

    def test_control_identity_campaign_and_classification_are_enforced(self):
        candidate = {"label": "accepted", "compiler_fingerprint": "a", "driver_sha256": "b"}
        result = {"incumbent": {"history_index": 70, **candidate}, "partition": "optimization",
                  "count": 15, "samples_per_actor_case": 5, "optimization_observations": 525,
                  "uncertainty": PROTOCOL["uncertainty"], "holdout_used": False,
                  "geomean_incumbent_over_candidate_kernel": 1.1,
                  "interval": [1.05, 1.15], "classification": "supported_improvement"}
        self.assertTrue(C.require_supported_confirmation(result, 70, candidate, PROTOCOL))
        with self.assertRaises(ValueError):
            C.require_supported_confirmation(None, 70, candidate, PROTOCOL)
        for key, value in [("holdout_used", True), ("optimization_observations", 600),
                           ("classification", "inconclusive"), ("interval", [float("nan"), 2])]:
            changed = copy.deepcopy(result)
            changed[key] = value
            with self.assertRaises(ValueError):
                C.require_supported_confirmation(changed, 70, candidate, PROTOCOL)
        result["incumbent"]["driver_sha256"] = "other"
        with self.assertRaises(ValueError):
            C.require_supported_confirmation(result, 70, candidate, PROTOCOL)

    def test_promotion_uses_interval_even_when_it_excludes_the_point(self):
        candidate = {"label": "accepted", "compiler_fingerprint": "a", "driver_sha256": "b"}
        result = {"incumbent": {"history_index": 70, **candidate}, "partition": "optimization",
                  "count": 15, "samples_per_actor_case": 5, "optimization_observations": 525,
                  "uncertainty": PROTOCOL["uncertainty"], "holdout_used": False}
        for point, interval, outcome, promoted in [
            (0.99, [1.01, 1.1], "supported_improvement", True),
            (1.01, [0.9, 0.99], "supported_regression", False),
            (1.1, [1.0, 1.2], "inconclusive", False),
        ]:
            with self.subTest(point=point, interval=interval):
                result.update(geomean_incumbent_over_candidate_kernel=point,
                              interval=interval, classification=outcome)
                self.assertEqual(C.require_supported_confirmation(result, 70, candidate, PROTOCOL), promoted)
        for point in (0, -1, float("nan"), float("inf")):
            with self.subTest(invalid_point=point):
                result.update(geomean_incumbent_over_candidate_kernel=point,
                              interval=[1.01, 1.1], classification="supported_improvement")
                with self.assertRaises(ValueError):
                    C.require_supported_confirmation(result, 70, candidate, PROTOCOL)

    def test_fresh_controls_cover_both_partitions_and_only_optimization_confirms(self):
        self.check_runner(prospective=False)

    def test_prospective_1620_observations_and_exact_replay(self):
        self.check_runner(prospective=True)

    def check_runner(self, prospective):
        # These are synthetic clocks from a mocked execute(), never a performance run.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fixture = root / "fixture"
            fixture.mkdir()
            spec = {"optimization": [f"o{i}" for i in range(15)],
                    "holdout": [f"h{i}" for i in range(15)], "dataset": "MINI", "numeric_profile": "F64"}
            cases = {name: {"inputs": [1], "expected": [1]} for name in spec["optimization"] + spec["holdout"]}
            driver, incumbent, reference = [root / name for name in ("candidate", "incumbent", "reference")]
            for path in (driver, incumbent, reference):
                path.write_text(path.name)
            baseline = {"driver_sha256": B.digest(reference), "runs": {},
                        "timing_boundaries": {"mech": "unchanged synthetic boundary"},
                        "validation_boundary": "synthetic checked output"}
            c_build = root / "c"
            c_build.mkdir()
            for name in cases:
                (fixture / (name + ".mec")).write_text(name)
                (c_build / name).write_text(name)
                baseline["runs"][name + "-mini"] = {"c_binary_sha256": B.digest(c_build / name),
                    "comparisons": {"kernel": {"mech": {"median_seconds": 2}}}}
            B.write(fixture / "baseline-m3-mini.json", baseline)
            for name in ("optimization-protocol.json", "cases.json"):
                B.write(fixture / name, {})
            B.write(fixture / "optimization-objective.json", B.read(B.FIXTURE / "optimization-objective.json"))
            history = {"entries": [{"candidate": {"label": "accepted", "compiler_fingerprint": "accepted-fp",
                                                    "driver_sha256": B.digest(incumbent)}}]}
            if prospective:
                history["entries"] *= B.read(B.SELECTION_POLICY_V2)["effective_from_history_index"]
            B.write(fixture / "performance-history.json", history)
            B.write(fixture / "performance-acceptance.json", {"accepted_history_index": 0,
                     "history_sha256": B.digest(fixture / "performance-history.json")})
            frozen = root / "freeze.json"
            args = SimpleNamespace(driver=driver, incumbent_driver=incumbent, reference_driver=reference,
                                   label="synthetic", output=frozen)
            calls = []
            def execute(argv, expected, expected_contract=None):
                calls.append(list(argv))
                return {"seconds": 2 if argv[0] == incumbent else 1, "process_seconds": 0,
                        "validation": {"count": len(expected), "finite": True, "max_absolute_error": 0}}
            with patch.object(B, "FIXTURE", fixture), patch.object(B, "protocol", return_value=(spec, cases)), \
                    patch.object(B, "compiler_fingerprint", return_value="candidate-fp"), \
                    patch.object(B, "command", return_value="synthetic"), \
                    patch.object(B, "execute", side_effect=execute), contextlib.redirect_stdout(io.StringIO()):
                B.freeze(args)
                for partition in ("optimization", "holdout"):
                    args = SimpleNamespace(driver=driver, incumbent_driver=incumbent, reference_driver=reference,
                                           freeze=frozen, samples=5, c_build=c_build,
                                           partition=partition, output=root / (partition + ".json"))
                    B.run(args)
                self.assertEqual(len(calls), 1620 if prospective else 1050)
                optimization = B.read(root / "optimization.json")
                holdout = B.read(root / "holdout.json")
                self.assertEqual(sum(len(run["observations"]) for run in optimization["runs"].values()),
                                 1095 if prospective else 525)
                self.assertEqual(sum(len(run["observations"]) for run in holdout["runs"].values()), 525)
                self.assertEqual(sum(row["actor"] == "incumbent" for run in holdout["runs"].values()
                                     for row in run["observations"]), 75)
                B.summarize(SimpleNamespace(optimization=root / "optimization.json", holdout=root / "holdout.json",
                                            output=root / "summary.json", history=None))
                summary = B.read(root / "summary.json")
                self.assertEqual(summary["confirmation"]["classification"], "supported_improvement")
                self.assertAlmostEqual(summary["confirmation"]["geomean_incumbent_over_candidate_kernel"], 2)
                self.assertFalse(summary["confirmation"]["holdout_used"])
                if prospective:
                    counts = summary["candidate"]["confirmation_observations"]
                    self.assertEqual(counts["total"], {"decision": 720, "reporting": 900, "total": 1620})
                    self.assertEqual(summary["confirmation"]["decision_observations"], 720)
                    self.assertEqual(summary["confirmation"]["reporting_observations"], 375)
                    for run in optimization["runs"].values():
                        kernel = run["comparisons"]["kernel"]
                        self.assertEqual(len(kernel["mech"]["samples_seconds"]), 24)
                        self.assertEqual(len(kernel["incumbent"]["samples_seconds"]), 24)
                        self.assertEqual(len(kernel["reference"]["samples_seconds"]), 5)
                        self.assertEqual(len(kernel["c"]["samples_seconds"]), 5)
                        self.assertEqual([row["pair"] for row in run["observations"]
                                          if row["mode"] == "kernel" and row["actor"] == "c"], [2, 7, 12, 17, 22])
                        pairs = [row["actor"] for row in run["observations"]
                                 if row["mode"] == "kernel" and row["actor"] in ("mech", "incumbent")]
                        self.assertEqual(pairs[::2].count("mech"), 12)
                        self.assertEqual(pairs[::2].count("incumbent"), 12)
                    self.assertEqual(summary["candidate"]["schema"], B.PROSPECTIVE_SCHEMA)
                    self.assertTrue(C.require_supported_confirmation(summary["confirmation"], 0,
                                      history["entries"][0]["candidate"], B.read(B.CONFIRMATION_PROTOCOL_V2)))
                    changed = copy.deepcopy(optimization)
                    changed["observation_counts"]["decision"] = 150
                    with self.assertRaisesRegex(ValueError, "observation counts"):
                        B.partition_comparison(changed, spec["optimization"])
                    changed = copy.deepcopy(optimization)
                    changed["candidate"]["confirmation_schedule_sha256"] = "bad schedule"
                    with self.assertRaisesRegex(ValueError, "schedule differs"):
                        B.partition_comparison(changed, spec["optimization"])
                B.summarize(SimpleNamespace(optimization=root / "optimization.json", holdout=root / "holdout.json",
                                            replay=root / "summary.json", history=None))
                for partition in ("optimization", "holdout"):
                    report = summary["matched_comparisons"][partition]
                    self.assertEqual(report["total_runtime"], B.ratio_change(2, 1))
                    self.assertAlmostEqual(report["equal_weight_geometric_mean"]["speedup_percent"], 100)
                    self.assertEqual(len(report["programs_by_descending_new_ratio"]), 15)
                # A legacy clock can be arbitrarily wrong without affecting a paired report.
                baseline["runs"]["h0-mini"]["comparisons"]["kernel"]["mech"]["median_seconds"] = 100
                self.assertEqual(B.partition_comparison(holdout, spec["holdout"]),
                                 summary["matched_comparisons"]["holdout"])
                missing = copy.deepcopy(holdout)
                missing["runs"]["h0"]["observations"].pop(0)
                with self.assertRaisesRegex(ValueError, "incomplete|observation counts"):
                    B.partition_comparison(missing, spec["holdout"])
                altered = copy.deepcopy(holdout)
                altered["runs"]["h0"]["comparisons"]["kernel"]["incumbent"]["median_seconds"] = 100
                with self.assertRaisesRegex(ValueError, "differs"):
                    B.partition_comparison(altered, spec["holdout"])
                altered = copy.deepcopy(holdout)
                altered["candidate"]["report_only"] = True
                B.write(root / "held.json", altered)
                with self.assertRaisesRegex(ValueError, "report-only"):
                    B.summarize(SimpleNamespace(optimization=root / "held.json", holdout=root / "holdout.json"))
                incumbent.write_text("changed")
                with self.assertRaisesRegex(ValueError, "current accepted driver"):
                    B.run(SimpleNamespace(**{**vars(args), "output": root / "must-not-run.json"}))
                self.assertFalse((root / "must-not-run.json").exists())


if __name__ == "__main__":
    unittest.main()
