"""Progress is earned by entire requirements, including their setup."""

import csv
import unittest

from scripts.draft16_progress import LEDGER, PLAN, ROOT, SETUP, progress, score


class ProgressTests(unittest.TestCase):
    def setUp(self):
        with (ROOT / LEDGER).open(encoding="utf-8", newline="") as stream:
            self.rows = {row["locator"]: row for row in csv.DictReader(stream)}

    def test_published_percentage(self):
        groups = progress(self.rows.values())
        self.assertEqual(len(groups), 283)
        self.assertIn("<!-- draft16-progress -->\n" + score(groups) + "\n",
                      PLAN.read_text(encoding="utf-8"))

    def test_extra_probe_and_subcase(self):
        groups = progress(self.rows.values())
        name = next(k for k, v in groups.items() if v == "complete")
        probe = dict(self.rows[name], locator="P-supplement")
        self.assertEqual(progress([*self.rows.values(), probe]), groups)
        child = dict(probe, locator=name + ".additional", stage="unverified")
        groups[name] = "partial"
        self.assertEqual(progress([*self.rows.values(), child]), groups)

    def test_setup_must_also_be_complete(self):
        groups = progress(self.rows.values())
        setup, parent = next((k, v) for k, v in SETUP.items() if groups[v] == "complete")
        self.rows[setup]["stage"] = "core planner"
        self.assertEqual(progress(self.rows.values())[parent], "partial")

    def test_missing_observation_or_requirement_cannot_raise_score(self):
        name = next(k for k, v in progress(self.rows.values()).items() if v == "complete")
        self.rows[name]["evidence"] = ""
        with self.assertRaisesRegex(ValueError, name):
            progress(self.rows.values())
        del self.rows[name]
        with self.assertRaisesRegex(ValueError, "locator set"):
            progress(self.rows.values())
