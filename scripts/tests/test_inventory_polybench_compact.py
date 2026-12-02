import importlib.util
import json
from pathlib import Path
import sys
import tempfile
from types import SimpleNamespace
import unittest


spec = importlib.util.spec_from_file_location(
    "compact_inventory", Path(__file__).resolve().parents[1] / "inventory-polybench-compact.py")
I = importlib.util.module_from_spec(spec)
spec.loader.exec_module(I)


STUB = r'''
import json
from pathlib import Path
import sys

source, inputs, samples, selection = sys.argv[1:]
mode, _, target = selection.partition("=")
case = Path(source).stem
assert samples == "0"
assert mode in ("emit-compact", "compact-layout")
assert json.loads(Path(inputs).read_text()) == {"x": 1.0}
with Path(__file__).with_suffix(".calls").open("a") as out:
    out.write(json.dumps({"name": case, "mode": mode, "samples": samples}) + "\n")
behaviors = json.loads(Path(__file__).with_suffix(".json").read_text())
behavior = behaviors.get(case, "ok")
report = {"status": "ok", "mode": mode,
          "execution_contract": "compact-whole-program-diagnostic",
          "bare_kernel_qualified": False, "performance_observations": 0}
if mode == "compact-layout":
    if behavior == "both-fail":
        print(json.dumps({"status": "error", "error": "layout is unsupported"}))
        sys.exit(0)
    report["inventory"] = {"recipes": {"pending:MatrixMultiply": 1, "scalar/control": 4}}
else:
    target = Path(target)
    report["path"] = str(target)
    if behavior in ("compile-fail", "both-fail"):
        print("unsupported recipe detail", file=sys.stderr)
        print(json.dumps({"status": "error", "error": "unsupported numeric primitive"}))
        sys.exit(0)
    metadata = target.with_suffix(".metadata.json")
    report["metadata"] = str(metadata)
    if behavior != "missing-object":
        target.write_bytes(b"object fixture: mech_compact_closed_v2")
    details = {"symbol": "mech_compact_closed_v2"}
    if behavior == "managed-mode":
        report.update(mode="emit-object", execution_contract="managed-checked")
    elif behavior == "managed-symbol":
        details["symbol"] = "mech_canonical_program_entry_v1"
    elif behavior == "regional-symbol":
        details["symbol"] = "mech_minimal_numeric_region_0"
        details["worker"] = {"symbol": "mech_compact_closed_v2"}
    elif behavior == "regional-unit":
        details["physical_unit"] = {"kind": "region"}
    elif behavior == "timing":
        report["samples_seconds"] = [0.1]
    elif behavior == "empty-timing":
        report["samples_seconds"] = []
    elif behavior == "qualified":
        report["bare_kernel_qualified"] = True
    elif behavior == "wrong-path":
        report["path"] = str(target.parent / "elsewhere.o")
    elif behavior == "missing-contract":
        del report["execution_contract"]
    elif behavior == "timing-error":
        report = {"status": "error", "error": "bad runtime", "samples_seconds": [0.1]}
    elif behavior == "malformed":
        print("not JSON")
        sys.exit(0)
    elif behavior == "exit-nonzero":
        metadata.write_text(json.dumps(details))
        print(json.dumps(report))
        sys.exit(7)
    if behavior != "missing-metadata":
        metadata.write_text(json.dumps(details))
print(json.dumps(report))
'''


class CompactInventoryTests(unittest.TestCase):
    def fixture(self, root, behaviors=None):
        fixture = root / "fixture"
        fixture.mkdir()
        entries = []
        for name in sorted(I.NAMES):
            source = fixture / (name + ".mec")
            source.write_text(f"-- fixed stub source {name}\nx = 1\n")
            entries.append({"name": name, "mech_sha256": I.digest(source), "inputs": {"x": 1.0}})
        (fixture / "cases.json").write_text(json.dumps({
            "schema": "mech.polybench.native-mini.v1", "dataset": "MINI",
            "suite": "PolyBench/C 4.2.1 beta", "cases": entries,
        }))
        (fixture / "optimization-protocol.json").write_text(json.dumps({
            "schema": "mech.polybench.optimization-protocol.v1", "dataset": "MINI",
            "suite": "PolyBench/C 4.2.1 beta", "optimization": list(I.OPTIMIZATION),
            "holdout": list(I.HOLDOUT),
        }))
        driver = root / "stub.py"
        driver.write_text("#!" + sys.executable + "\n" + STUB)
        driver.chmod(0o755)
        driver.with_suffix(".json").write_text(json.dumps(behaviors or {}))
        return SimpleNamespace(fixture=fixture, driver=driver, output=root / "receipt.json")

    def calls(self, args):
        return [json.loads(line) for line in args.driver.with_suffix(".calls").read_text().splitlines()]

    def test_all_objects_are_only_compilation_coverage(self):
        with tempfile.TemporaryDirectory() as temp:
            args = self.fixture(Path(temp))
            receipt = I.run(args)
            self.assertTrue(receipt["inventory_complete"])
            self.assertTrue(receipt["object_coverage_complete"])
            self.assertEqual(receipt["emitted_objects"], 30)
            self.assertEqual(receipt["exit_code"], 0)
            self.assertFalse(receipt["bare_kernel_qualified"])
            self.assertFalse(receipt["correctness_verified"])
            self.assertEqual(receipt["performance_observations"], 0)
            self.assertEqual(receipt["holdout_performance_observations"], 0)
            self.assertEqual(receipt["coverage_by_partition"], {
                "optimization": {"attempted": 15, "objects_emitted": 15},
                "holdout": {"attempted": 15, "objects_emitted": 15},
            })
            self.assertEqual(len(self.calls(args)), 30)
            self.assertTrue(all(call["mode"] == "emit-compact" for call in self.calls(args)))
            for row in receipt["cases"]:
                for identity in (row["source"], row["inputs"], row["emission"]["object"],
                                 row["emission"]["metadata"]):
                    self.assertEqual(identity["sha256"], I.digest(identity["path"]))
            self.assertEqual(json.loads(args.output.read_text()), receipt)
            with self.assertRaisesRegex(ValueError, "cannot be overwritten"):
                I.run(args)

    def test_failed_compilations_do_not_stop_or_inflate_coverage(self):
        with tempfile.TemporaryDirectory() as temp:
            args = self.fixture(Path(temp), {"2mm": "compile-fail", "trmm": "both-fail"})
            receipt = I.run(args)
            self.assertTrue(receipt["inventory_complete"])
            self.assertFalse(receipt["object_coverage_complete"])
            self.assertEqual(receipt["emitted_objects"], 28)
            self.assertEqual(receipt["exit_code"], 1)
            self.assertEqual(receipt["invalid_driver_results"], 0)
            self.assertFalse(receipt["bare_kernel_qualified"])
            records = {row["name"]: row for row in receipt["cases"]}
            failed = records["2mm"]
            self.assertEqual(failed["emission"]["status"], "diagnostic-failed")
            self.assertEqual(failed["emission"]["failure_classification"], "unclassified-driver-error")
            self.assertIn("unsupported numeric primitive", failed["emission"]["error"])
            self.assertIn("unsupported recipe detail", Path(failed["emission"]["stderr"]["path"]).read_text())
            self.assertEqual(failed["inventory"]["pending_recipes"], {"pending:MatrixMultiply": 1})
            self.assertEqual(records["trmm"]["inventory"]["status"], "diagnostic-failed")
            calls = self.calls(args)
            self.assertEqual(len(calls), 32)
            for name in I.NAMES:
                self.assertEqual(sum(call["name"] == name and call["mode"] == "emit-compact"
                                     for call in calls), 1)
            self.assertTrue(all(call["samples"] == "0" for call in calls))

    def test_missing_managed_regional_and_timed_success_claims_are_rejected(self):
        invalid = (
            "missing-object", "missing-metadata", "managed-mode", "managed-symbol",
            "regional-symbol", "regional-unit", "timing", "empty-timing", "qualified",
            "wrong-path", "missing-contract", "timing-error", "malformed", "exit-nonzero",
        )
        behaviors = dict(zip(sorted(I.NAMES), invalid))
        with tempfile.TemporaryDirectory() as temp:
            args = self.fixture(Path(temp), behaviors)
            receipt = I.run(args)
            self.assertTrue(receipt["inventory_complete"])
            self.assertEqual(receipt["emitted_objects"], 30 - len(invalid))
            self.assertFalse(receipt["object_coverage_complete"])
            self.assertEqual(receipt["invalid_driver_results"], len(invalid))
            self.assertEqual(receipt["exit_code"], 2)
            self.assertFalse(receipt["bare_kernel_qualified"])
            for row in receipt["cases"]:
                if row["name"] in behaviors:
                    with self.subTest(behavior=behaviors[row["name"]]):
                        self.assertEqual(row["emission"]["status"], "invalid-driver-result")
                        self.assertTrue(row["emission"]["error"])
                        self.assertEqual(row["inventory"]["status"], "inventory-available")
            self.assertEqual(sum(call["mode"] == "emit-compact" for call in self.calls(args)), 30)

    def test_changed_source_is_rejected_before_any_driver_invocation(self):
        with tempfile.TemporaryDirectory() as temp:
            args = self.fixture(Path(temp))
            (args.fixture / "gemm.mec").write_text("modified benchmark\n")
            with self.assertRaisesRegex(ValueError, "SHA256 mismatch: gemm"):
                I.run(args)
            self.assertFalse(args.driver.with_suffix(".calls").exists())
            self.assertFalse(args.output.exists())

    def test_changed_split_is_rejected_before_any_driver_invocation(self):
        with tempfile.TemporaryDirectory() as temp:
            args = self.fixture(Path(temp))
            protocol_path = args.fixture / "optimization-protocol.json"
            protocol = json.loads(protocol_path.read_text())
            protocol["optimization"][0], protocol["holdout"][0] = (
                protocol["holdout"][0], protocol["optimization"][0])
            protocol_path.write_text(json.dumps(protocol))
            with self.assertRaisesRegex(ValueError, "fixed 15/15 partition changed"):
                I.run(args)
            self.assertFalse(args.driver.with_suffix(".calls").exists())


if __name__ == "__main__":
    unittest.main()
