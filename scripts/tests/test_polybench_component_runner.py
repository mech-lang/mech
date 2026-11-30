import contextlib
import importlib.util
import io
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("component_runner", Path(__file__).resolve().parents[1] / "probe-polybench-component.py")
R = importlib.util.module_from_spec(spec)
spec.loader.exec_module(R)


class RunnerTests(unittest.TestCase):
    def test_fresh_actor_processes_and_integrity_work_between_complete_blocks(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve()
            fixture = root / "fixture"
            (fixture / "training-experiments").mkdir(parents=True)
            cases = [f"case{i}" for i in range(15)]
            output = root / "campaign.json"
            q = root / "qualification.json"
            q.write_text(json.dumps({"execution_reports": {name: "exact" for name in cases}}))
            plan = {"campaign_id": R.component.CAMPAIGN_ID, "cases": cases,
                    "domain": {"affected": cases[:1], "unaffected": cases[1:]},
                    "schedule": R.component.schedule(cases), "campaign_output": str(output),
                    "worktree": str(root), "pinned_files": {"qualification": {"path": str(q)}},
                    "actors": {"A": {"driver": "accepted", "setting": None},
                               "B": {"driver": "common", "setting": "0"},
                               "C": {"driver": "common", "setting": None}}}
            path = root / "plan.json"
            path.write_text(json.dumps(plan))
            (fixture / "training-experiments/typed-f64-residence-component-plan.json").write_bytes(path.read_bytes())
            calls, checks = [], []
            class Child:
                def __init__(self, argv, **kwargs):
                    row = plan["schedule"][len(calls)]
                    self.pid = 1000 + len(calls)
                    expected = plan["actors"][row["actor"]]
                    self_test.assertEqual(argv[0], expected["driver"])
                    self_test.assertEqual(kwargs["env"].get("MECH_NATIVE_GENERATOR_F64_HOMES"), expected["setting"])
                    calls.append((argv, kwargs["env"].copy()))
                    kwargs["stdout"].write(json.dumps({"status": "ok", "samples_seconds": [1],
                                                       "report": "exact", "values": [1]}))
                def wait(self, timeout):
                    return 0
            self_test = self
            args = SimpleNamespace(no_owned_jobs=True, plan=path, output=output)
            with patch.object(R, "FIXTURE", fixture), \
                 patch.object(R, "identities", side_effect=lambda p: checks.append(len(calls))), \
                 patch.object(R, "sources", return_value=({"optimization": cases}, {
                     name: {"inputs": {}, "expected": [1]} for name in cases})), \
                 patch.object(R.subprocess, "Popen", Child), contextlib.redirect_stdout(io.StringIO()):
                R.run(args)
            receipt = json.loads(output.read_text())
            self.assertTrue(receipt["complete"])
            self.assertEqual(len(receipt["observations"]), 810)
            self.assertEqual(len({row["pid"] for row in receipt["observations"]}), 810)
            self.assertEqual(checks, list(range(0, 811, 45)))
            self.assertEqual(receipt["holdout_observations"], 0)
            # A completed fixed campaign cannot be overwritten or extended.
            with patch.object(R, "FIXTURE", fixture), patch.object(R, "identities"), \
                 patch.object(R, "sources", return_value=({"optimization": cases}, {})):
                with self.assertRaisesRegex(ValueError, "cannot be overwritten"):
                    R.run(args)


if __name__ == "__main__":
    unittest.main()
