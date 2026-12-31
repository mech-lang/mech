"""Guard the compiler cutover denominator against missing or filtered tests."""

import hashlib
import subprocess
import sys
import unittest
from unittest.mock import patch

from scripts import draft16_merge_progress as tracker
from scripts.draft16_merge_progress import compare, read_run


def log(name, result):
    counts = [int(result == key) for key in ("ok", "FAILED", "ignored")]
    return (f"     Running tests/{name}.rs (target/debug/deps/{name})\n"
            f"test same_name ... {result}\n"
            f"test result: {result}. {counts[0]} passed; {counts[1]} failed; "
            f"{counts[2]} ignored; 0 measured; 0 filtered out; finished in 0.01s\n")


class MergeProgress(unittest.TestCase):
    def test_published_checkpoint_has_a_tested_revision_and_an_exit(self):
        report = (tracker.ROOT / tracker.REPORT).read_text(encoding="utf-8")
        revision, section = tracker.checkpoint(report)
        self.assertIn(revision, section)
        self.assertIn("**Next**", section)
        self.assertNotIn("<!--", section)
        self.assertIn("Previous | Current | Finish line", section)
        for invalid in [report * 2, report.replace(revision, "unknown"),
                        report.replace("**Next**", ""), report.replace("Finish line", "")]:
            with self.subTest(), self.assertRaises(ValueError):
                tracker.checkpoint(invalid)

    @patch.object(tracker.subprocess, "check_output")
    @patch.object(tracker.subprocess, "run")
    def test_checkpoint_distinguishes_changed_sources_and_missing_history(self, diff, added):
        revision = "deafbeef00"
        for code, files, expected in [(0, b"", "match"), (1, b"", "changes"),
                                      (0, b"src/new.rs", "changes"), (128, b"", "Unable")]:
            diff.return_value.returncode = code
            added.return_value = files
            with self.subTest(code=code, files=files):
                self.assertIn(expected, tracker.source_status(revision))
        # The combined compiler includes Mech source libraries. Check both
        # edits to a tracked compressor and newly added library sources.
        self.assertIn("libraries", diff.call_args.args[0])
        self.assertIn("libraries", added.call_args.args[0])
        diff.side_effect = FileNotFoundError()
        self.assertIn("Unable", tracker.source_status(revision))

    def test_status_is_separate_from_a_complete_test_run(self):
        command = [sys.executable, "-B", str(tracker.ROOT / "scripts/draft16_merge_progress.py")]
        completed = subprocess.run(command + ["--status"], capture_output=True, text=True, check=True)
        self.assertIn("Finish line", completed.stdout)
        self.assertIn("Next", completed.stdout)
        self.assertIn("Remaining work", completed.stdout)
        self.assertIn("#1073", completed.stdout)
        self.assertNotIn("](https://github.com/", completed.stdout)
        for args in [["--status", "old", "new"], ["--status", "--json"],
                     ["--status", "--standalone"], ["old"]]:
            with self.subTest(args=args):
                self.assertEqual(subprocess.run(command + args, capture_output=True).returncode, 2)

    def test_added_tests_cannot_erase_old_failures(self):
        baseline = read_run(log("a", "FAILED") + log("b", "FAILED") + log("c", "ok"))
        current = read_run(log("a", "ignored") + log("c", "FAILED") + log("d", "ok"))
        change = compare(baseline, current)
        self.assertEqual(change["recovered"], [])
        self.assertEqual(change["remaining"], ["tests/a.rs:same_name", "tests/b.rs:same_name"])
        self.assertEqual(change["missing"], ["tests/b.rs:same_name"])
        self.assertEqual(change["new_failures"], ["tests/c.rs:same_name"])
        self.assertEqual(change["ignored"], ["tests/a.rs:same_name"])

    def test_standalone_rejects_a_different_experiment_or_a_production_run(self):
        before = read_run(log("a", "FAILED"))
        with self.assertRaisesRegex(ValueError, "1,525-test standalone"):
            tracker.require_baseline(before, True)
        digest = hashlib.sha256(b"tests/a.rs:same_name FAILED\n").hexdigest()
        with patch.object(tracker, "STANDALONE_BASELINE", digest):
            tracker.require_baseline(before, True)
            with self.assertRaisesRegex(ValueError, "1,560-test cutover"):
                tracker.require_baseline(before, False)
            with self.assertRaises(ValueError):
                tracker.require_baseline(read_run(log("a", "ok")), True)

    def test_open_counts_include_regressions_missing_and_ignored_cases_once(self):
        baseline = read_run(log("a", "FAILED") + log("b", "FAILED") + log("c", "ok"))
        current = read_run(log("a", "ignored") + log("c", "FAILED") + log("d", "ok"))
        rows = tracker.open_by_suite(compare(baseline, current))
        self.assertEqual(rows, {"tests/a.rs": 1, "tests/b.rs": 1, "tests/c.rs": 1})
        complete = read_run(log("a", "ok") + log("b", "ok") + log("c", "ok"))
        self.assertEqual(tracker.open_by_suite(compare(baseline, complete)), {})

    def test_recovery_is_measured_by_name_and_suite(self):
        previous = read_run(log("x", "FAILED") + log("y", "ok"))
        current = read_run(log("x", "ok") + log("y", "ok"))
        self.assertEqual(compare(previous, current)["recovered"], ["tests/x.rs:same_name"])

    def test_refuse_partial_or_duplicate_evidence(self):
        full = log("x", "ok")
        for bad in ["", full.split("test result:")[0], full * 2,
                    full.replace("0 filtered", "1 filtered"), full.replace("1 passed", "2 passed")]:
            with self.subTest(log=bad), self.assertRaises(ValueError):
                read_run(bad)


if __name__ == "__main__":
    unittest.main()
