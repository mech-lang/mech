"""Progress is earned by entire requirements, including their setup."""

from collections import Counter
import csv
import unittest

from scripts.draft16_progress import (
    LEDGER, PLAN, ROOT, SETUP, activation_score, audit_references, breakdown, case_report, history_table,
    issue_table, outcome_table, progress, remaining_table, score, section_table, temporal_score,
)


class ProgressTests(unittest.TestCase):
    def setUp(self):
        with (ROOT / LEDGER).open(encoding="utf-8", newline="") as stream:
            self.rows = {row["locator"]: row for row in csv.DictReader(stream)}

    def test_activation_addendum_cannot_replace_temporal_cases(self):
        rows = self.rows.values()
        before = temporal_score(rows)
        groups = progress(rows)
        for name, row in self.rows.items():
            if name.startswith("C-0603.trigger"):
                row["stage"] = "unverified"
        self.assertIn("0 of 12", activation_score(rows))
        self.rows["C-0603.trigger02"]["stage"] = "partial"
        self.assertIn("1 partial · 11 unverified", activation_score(rows))
        self.assertEqual(before, temporal_score(rows))
        self.assertEqual(groups.keys(), progress(rows).keys())
        del self.rows["C-0603.trigger12"]
        with self.assertRaisesRegex(ValueError, "A01"):
            activation_score(rows)

    def test_temporal_cases_have_a_separate_denominator_and_cannot_disappear(self):
        rows = self.rows.values()
        before = progress(rows)
        for name, row in self.rows.items():
            if name.startswith("C-0603.temporal"):
                row["stage"] = "unverified"
        self.assertIn("0 of 22", temporal_score(rows))
        self.assertIn("0 partial · 22 unverified", temporal_score(rows))
        self.rows["C-0603.temporal01"]["stage"] = "partial"
        self.assertIn("0 of 22", temporal_score(rows))
        self.assertIn("1 partial · 21 unverified", temporal_score(rows))
        self.rows["C-0603.temporal02"]["stage"] = "published"
        self.assertIn("1 of 22 cases complete · 21 open · 1 partial · 20 unverified", temporal_score(rows))
        self.assertEqual(before.keys(), progress(rows).keys())
        self.assertNotEqual("complete", progress(rows)["C-0603"])
        del self.rows["C-0603.temporal22"]
        with self.assertRaisesRegex(ValueError, "T01"):
            temporal_score(rows)

    def test_case_includes_the_whole_group_even_when_requested_by_child_or_setup(self):
        rows = self.rows.values()
        groups = progress(rows)
        report = case_report(rows, groups, "C-0195")
        self.assertEqual(report, case_report(rows, groups, "C-0201"))
        self.assertIn("C-0195 ·", report)
        self.assertIn("C-0201 ·", report)
        self.assertNotIn("C-0559", report)
        self.rows["C-0559.4"].update(stage="unverified", evidence="", revision="")
        report = case_report(rows, progress(rows), "C-0559.4")
        self.assertEqual(report, case_report(rows, progress(rows), "C-0559"))
        self.assertIn("Release staged allocations once.", report)
        self.assertIn("Related control", report)
        self.assertIn("C-0559.5 ·", report)
        for key in ("expected", "test_or_related_control", "evidence", "revision"):
            self.assertIn(self.rows["C-0463"][key], case_report(rows, groups, "C-0463"))

    def test_case_does_not_fabricate_credit_for_missing_or_unscored_rows(self):
        rows = self.rows.values()
        groups = progress(rows)
        for name in ("C-0559.999", "P-170", "C-0113"):
            with self.assertRaisesRegex(ValueError, name):
                case_report(rows, groups, name)

    def test_outcomes_count_whole_groups_once_per_stage(self):
        groups = {"C-0201": "complete", "S-0324": "partial", "S-0854": "unverified",
                  "C-0559": "complete", "C-0587": "complete"}
        rows = [
            dict(locator="C-0195", stage="published"),  # setup of C-0201
            dict(locator="C-0201", stage="published and compile rejection"),
            dict(locator="C-0201.1", stage="compile rejection"),
            dict(locator="C-0559", stage="published and turn abort"),
            dict(locator="C-0587", stage="published, compile rejection and turn abort"),
            dict(locator="C-0587.a", stage="required admission rejection"),
            dict(locator="S-0324.1", stage="published and turn abort"),
            dict(locator="S-0854", stage="unverified"),
            dict(locator="P-170", stage="published"),
        ]
        table = outcome_table(rows, groups)
        self.assertIn("| Result published | 3 |", table)
        self.assertIn("| Compile rejection | 2 |", table)
        self.assertIn("| Admission rejection | 1 |", table)
        self.assertIn("| Turn aborted | 2 |", table)
        self.assertIn("| Regression passed | 0 |", table)
        self.assertIn("3 distinct completed groups", table)
        self.assertIn(outcome_table(self.rows.values(), progress(self.rows.values())),
                      PLAN.read_text(encoding="utf-8"))

    def test_audit_checks_each_reference_at_its_own_revision(self):
        rows = [
            dict(locator="C-0481", revision="a" * 10, test_or_related_control="first / second"),
            dict(locator="C-0481.1", revision="a" * 10, test_or_related_control="first, CLI unit controls"),
            dict(locator="C-0482", revision="b" * 10, test_or_related_control="second"),
            dict(locator="C-0559", revision="", test_or_related_control="uncredited"),
        ]
        groups = {"C-0481": "complete", "C-0482": "complete", "C-0559": "partial"}
        calls = []

        def lookup(revision):
            calls.append(revision)
            return {"first", "second"} if revision == "a" * 10 else {"second"}

        report = "Confirm the CLI unit controls."
        result = audit_references(rows, groups, report, lookup)
        self.assertIn("3 rows from 2 revisions, 2 Rust function names and 1 documented CLI", result)
        self.assertEqual(calls, ["a" * 10, "b" * 10])
        with self.assertRaisesRegex(ValueError, "C-0481.1.*CLI unit controls"):
            audit_references(rows, groups, "", lookup)
        rows[2]["test_or_related_control"] = "first"
        with self.assertRaisesRegex(ValueError, "bbbbbbbbbb.*first.*C-0482"):
            audit_references(rows, groups, report, lookup)

    def test_published_percentage(self):
        groups = progress(self.rows.values())
        self.assertEqual(len(groups), 283)
        self.assertIn(remaining_table(self.rows.values(), groups), PLAN.read_text(encoding="utf-8"))
        self.assertIn("<!-- draft16-progress -->\n" + score(groups) + "\n",
                      PLAN.read_text(encoding="utf-8"))

    def test_each_group_has_one_vote_in_the_section_table(self):
        rows = self.rows.values()
        groups = progress(rows)
        counts = breakdown(rows, groups)
        self.assertEqual(sum(counts.values(), Counter()), Counter(groups.values()))
        self.assertIn(section_table(rows, groups), PLAN.read_text(encoding="utf-8"))
        name = next(iter(groups))
        self.rows[name]["section"] = "11.99"
        with self.assertRaisesRegex(ValueError, name):
            breakdown(rows, groups)

    def test_remaining_lists_reopened_groups_once_at_the_assertion(self):
        rows = self.rows.values()
        for setup in ("C-0195", "C-0201.1"):
            self.rows[setup]["stage"] = "unverified"
        self.rows["C-0201"].update(
            stage="published", expected="Keep a | b\nas one entry", revision="f" * 10,
            evidence="control", test_or_related_control="example",
        )
        groups = progress(rows)
        table = remaining_table(rows, groups)
        self.assertEqual(table.count("| C-0201 ·"), 1)
        self.assertIn("| partial | Keep a &#124; b as one entry |", table)
        for key in ("C-0195", "C-0201.1", "C-0113", "P-170"):
            self.assertNotIn(key, table)
        self.assertEqual(len(table.splitlines()) - 2,
                         sum(s != "complete" for s in groups.values()))
        self.assertEqual(remaining_table(rows, dict.fromkeys(groups, "complete")),
                         "All recorded groups have evidence.")

    def test_issue_totals_use_the_assertion_and_rank_remaining_work(self):
        groups = progress(self.rows.values())
        table = issue_table(self.rows.values(), groups)
        self.assertIn(table, PLAN.read_text(encoding="utf-8"))
        # Separate a setup, a child and a probe from the assertion's issue.
        url = "https://github.com/mech-lang/mech/issues/"
        rows = [
            {"locator": name, "issue": url + str(issue)}
            for name, issue in [("S-0041", 1), ("C-0201", 2), ("C-0195", 1),
                                ("C-0201.1", 1), ("P-1", 1), ("S-0052", 2),
                                ("S-0080", 2), ("S-0084", 3)]
        ]
        table = issue_table(rows, {"S-0041": "partial", "C-0201": "partial",
                                   "S-0052": "unverified", "S-0080": "complete",
                                   "S-0084": "complete"})
        self.assertIn("2 left | 33.3% | 1/3 | 1 | 1 |", table)
        self.assertLess(table.index("[#2]"), table.index("[#1]"))
        self.assertNotIn("[#3]", table)
        rows[0]["issue"] = ""
        with self.assertRaisesRegex(ValueError, "S-0041"):
            issue_table(rows, groups)

    def test_history_uses_full_counts_and_includes_reopened_groups(self):
        groups = progress(self.rows.values())
        name = next(k for k, v in groups.items() if v == "complete")
        reopened = {**groups, name: "partial"}
        table = history_table([("old", groups), ("new", reopened)], reopened)
        self.assertNotIn("Working tree", table)
        self.assertIn("-0.4 |", table)
        table = history_table([("old", reopened)], groups)
        self.assertIn("Working tree", table)
        self.assertIn("+0.4 |", table)
        self.assertEqual(table.count("/283"), 2)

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
