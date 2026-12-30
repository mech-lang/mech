"""Guard the compiler cutover denominator against missing or filtered tests."""

import unittest

from scripts.draft16_merge_progress import compare, read_run


def log(name, result):
    counts = [int(result == key) for key in ("ok", "FAILED", "ignored")]
    return (f"     Running tests/{name}.rs (target/debug/deps/{name})\n"
            f"test same_name ... {result}\n"
            f"test result: {result}. {counts[0]} passed; {counts[1]} failed; "
            f"{counts[2]} ignored; 0 measured; 0 filtered out; finished in 0.01s\n")


class MergeProgress(unittest.TestCase):
    def test_added_tests_cannot_erase_old_failures(self):
        baseline = read_run(log("a", "FAILED") + log("b", "FAILED") + log("c", "ok"))
        current = read_run(log("a", "ignored") + log("c", "FAILED") + log("d", "ok"))
        change = compare(baseline, current)
        self.assertEqual(change["recovered"], [])
        self.assertEqual(change["remaining"], ["tests/a.rs:same_name", "tests/b.rs:same_name"])
        self.assertEqual(change["missing"], ["tests/b.rs:same_name"])
        self.assertEqual(change["new_failures"], ["tests/c.rs:same_name"])
        self.assertEqual(change["ignored"], ["tests/a.rs:same_name"])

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
