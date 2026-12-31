"""Count fully evidenced Draft 16 groups in the public Platform ledger."""

import argparse
from collections import Counter
import csv
import hashlib
import io
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
LEDGER = Path("docs/design/measurements/draft16-platform.csv")
ISSUE_BASE = "https://github.com/mech-lang/mech/issues/"
PLAN = ROOT / "docs/design/draft16-implementation-plan.md"
# SHA-256 of the sorted, LF-separated original locator IDs at 7e6bf7f6fa.
# Changes to the scope need an explicit rebaseline, even at the same count.
START = "7e6bf7f6fa8da2eb9474ec46ab7a0dfac3b71785"
BASELINE = "53be122c7daecf2e1de45b10eaaac323cef003d6c87e99d3bad3f00e894b98e6"
EXCLUDED = {
    # Headings, historical baseline and design discussion
    "S-0248", "C-0037", "C-0123", "C-0127", "C-0593", "C-0651",
    "C-0657", "C-0689", "C-0704",
    # MechScript and optional experiments
    "C-0113", "C-0467", "C-0616", "C-0637",
}
# Setup and the associated assertion share one vote. Both need evidence.
SETUP = {
    "C-0195": "C-0201", "C-0207": "C-0214", "C-0223": "C-0221",
    "C-0292": "C-0300", "C-0335": "C-0343", "C-0345": "C-0361",
    "C-0368": "C-0373", "C-0488": "C-0502", "C-0516": "C-0514",
    "C-0533": "C-0531", "C-0569": "C-0567",
}
# Each stage is a ledger value. Composite stages supply multiple observations
# for one requirement. Keep the scoring and reporting vocabularies together.
OUTCOMES = {
    "published": "Result published",
    "compile rejection": "Compile rejection",
    "required admission rejection": "Admission rejection",
    "turn abort": "Turn aborted",
    "regression passed": "Regression passed",
}
STAGES = {
    **{name: (name,) for name in OUTCOMES},
    "published and compile rejection": ("published", "compile rejection"),
    "published and turn abort": ("published", "turn abort"),
    "compile rejection and turn abort": ("compile rejection", "turn abort"),
    "published, compile rejection and turn abort": ("published", "compile rejection", "turn abort"),
}
COMPLETE = frozenset(STAGES)


def group_for(locator):
    parent = locator.split(".", 1)[0]
    if parent.startswith("P-") or parent in EXCLUDED:
        return None
    return SETUP.get(parent, parent)


def progress(rows):
    groups = {}
    seen = set()
    for row in rows:
        name = row["locator"]
        if not name or name in seen:
            raise ValueError(f"Missing or duplicate locator {name!r}")
        seen.add(name)
        group = group_for(name)
        if group is None:
            continue
        stage = row["stage"]
        if stage in COMPLETE:
            if (not row["test_or_related_control"].strip() or not row["evidence"].strip()
                    or not re.fullmatch(r"[0-9a-f]{10,40}", row["revision"])):
                raise ValueError(f"{name} needs a test, observation and revision")
        elif stage not in {"partial", "core planner", "unverified"}:
            raise ValueError(f"{name} has unknown stage {stage!r}")
        groups.setdefault(group, set()).add(stage)

    original = {name for name in seen if "." not in name and not name.startswith("P-")}
    digest = hashlib.sha256("\n".join(sorted(original)).encode()).hexdigest()
    if digest != BASELINE or groups.keys() != original - EXCLUDED - SETUP.keys():
        raise ValueError("Original locator set changed or subcase has no parent")
    return {
        name: ("complete" if stages <= COMPLETE else
               "unverified" if stages == {"unverified"} else "partial")
        for name, stages in groups.items()
    }


def extension_score(rows, key, prefix, count, section, title):
    """Additional obligations under C-0603 keep separate denominators."""
    root = f"C-0603.{key}"
    cases = {r["locator"]: r for r in rows if r["locator"].startswith(root)}
    expected = {f"{root}{i:02}" for i in range(1, count + 1)}
    if cases.keys() != expected:
        raise ValueError(f"Expected exactly {prefix}01–{prefix}{count:02} under C-0603")
    for locator, row in cases.items():
        number = locator[-2:]
        if row["section"] != section or not row["case"].startswith(f"{prefix}{number} "):
            raise ValueError(f"{locator} needs its matching §{section} case")
        issue_number(row)
    done = sum(r["stage"] in COMPLETE for r in cases.values())
    partial = sum(r["stage"] == "partial" for r in cases.values())
    unverified = sum(r["stage"] == "unverified" for r in cases.values())
    return (f"**{title}** · {done} of {count} cases complete · {count - done} open"
            f" · {partial} partial · {unverified} unverified")


def temporal_score(rows):
    return extension_score(rows, "temporal", "T", 22, "11.9.3", "Temporal coeffects")


def activation_score(rows):
    return extension_score(rows, "trigger", "A", 12, "11.9.4", "Activation triggers")


def case_report(rows, groups, locator):
    """Show all evidence needed to earn a single group, including related setup."""
    index = {row["locator"]: row for row in rows}
    if locator not in index:
        raise ValueError(f"Unknown ledger entry {locator}")
    group = group_for(locator)
    if group is None:
        raise ValueError(f"{locator} is outside the 283 required groups")
    parent = index[group]
    lines = [f"## {group} · §{parent['section']} · {parent['case']} · {groups[group]}",
             parent["issue"]]
    for name, row in index.items():
        if group_for(name) != group:
            continue
        lines.extend(["", f"{name} · {row['stage']}", f"  Expected  {row['expected']}"])
        if row["evidence"]:
            lines.append(f"  Observed  {row['evidence']}")
        if row["test_or_related_control"]:
            label = "Test" if row["stage"] in COMPLETE else "Related control"
            lines.append(f"  {label}  {row['test_or_related_control']}")
        if row["revision"]:
            lines.append(f"  Revision  {row['revision']}")
    return "\n".join(lines)


def outcome_table(rows, groups):
    """Describe what the existing score covers without changing its denominator."""
    observed = {stage: set() for stage in OUTCOMES}
    for row in rows:
        group = group_for(row["locator"])
        if groups.get(group) == "complete":
            for stage in STAGES[row["stage"]]:
                observed[stage].add(group)
    total = sum(status == "complete" for status in groups.values())
    lines = ["| Observed outcome | Completed groups |", "| --- | ---: |"]
    lines.extend(f"| {label} | {len(observed[name])} |" for name, label in OUTCOMES.items())
    lines.extend(["", f"These rows overlap. Each of the {total} distinct completed groups "
                  "earns one point, even when it covers several outcomes."])
    return "\n".join(lines)


def score(groups):
    done = list(groups.values()).count("complete")
    partial = list(groups.values()).count("partial")
    total = len(groups)
    return (f"**{done / total:.1%} verified** · {done} of {total} groups complete · "
            f"{partial} partial · {total - done - partial} unverified")


# Each group belongs to the section of its assertion. Keep the language rules
# and the conformance examples separate so test-heavy areas are visible.
AREAS = {
    "§§1–2 Syntax, names and modules": ("1", "2"),
    "§3 Parameters and shapes": ("3",),
    "§§4–5 Numbers, units and refinements": ("4", "5"),
    "§§6–9 Calls, authority, ownership and turns": ("6", "7", "8", "9"),
    "§10 Worked examples": ("10",),
    "§11.1 Revised compiler baseline": ("11.1",),
    "§§11.2–11.3 Interfaces, syntax and inference": ("11.2", "11.3"),
    "§11.4 Numeric and dimensional results": ("11.4",),
    "§§11.5–11.8 Calls, bounds, names and scope": ("11.5", "11.6", "11.7", "11.8"),
    "§11.9 Combined cases, recovery and write limits": ("11.9",),
    "§§12–13 and Appendix A Implementation and migration": ("12", "13", "A"),
}


def breakdown(rows, groups):
    """Partition already scored groups without awarding extra points."""
    sections = {row["locator"]: row["section"] for row in rows}
    areas = {prefix: label for label, prefixes in AREAS.items() for prefix in prefixes}
    counts = {label: Counter() for label in AREAS}
    for name, status in groups.items():
        section = sections[name]
        parts = section.split(".")
        prefix = ".".join(parts[:2]) if parts[0] == "11" else parts[0]
        if prefix not in areas:
            raise ValueError(f"Unmapped section {section!r} for {name}")
        counts[areas[prefix]][status] += 1
    return counts


def coverage_table(title, totals):
    lines = [
        f"| {title} | Verified | Complete | Partial | Unverified |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    for label, counts in totals:
        total = sum(counts.values())
        done = counts["complete"]
        if total:
            lines.append(f"| {label} | {done / total:.1%} | {done}/{total} "
                         f"| {counts['partial']} | {counts['unverified']} |")
    return "\n".join(lines)


def section_table(rows, groups):
    return coverage_table("Scope", breakdown(rows, groups).items())


def issue_number(row):
    issue = re.fullmatch(re.escape(ISSUE_BASE) + r"([1-9][0-9]*)", row["issue"])
    if not issue:
        raise ValueError(f"{row['locator']} needs a public Mech issue")
    return int(issue[1])


def remaining_table(rows, groups):
    """One entry per open group, even if only a setup or child lacks evidence."""
    lines = [
        "| Group | Evidence | Required behavior | Issue |",
        "| --- | --- | --- | --- |",
    ]
    for row in rows:
        name = row["locator"]
        if name not in groups or groups[name] == "complete":
            continue
        number = issue_number(row)
        expected = " ".join(row["expected"].split()).replace("|", "&#124;")
        lines.append(f"| {name} · §{row['section']} | {groups[name]} | {expected} "
                     f"| [#{number}]({ISSUE_BASE}{number}) |")
    return "\n".join(lines) if len(lines) > 2 else "All recorded groups have evidence."


def issue_table(rows, groups):
    """Rank remaining groups by the issue on the assertion, never on its setup."""
    issues = {}
    for row in rows:
        name = row["locator"]
        if name not in groups:
            continue
        issues.setdefault(issue_number(row), Counter())[groups[name]] += 1

    remaining = []
    for number, counts in issues.items():
        left = counts["unverified"] + counts["partial"]
        if left:
            remaining.append((left, number))
    remaining.sort(key=lambda pair: (-pair[0], pair[1]))
    return coverage_table("Issue", (
        (f"[#{number}]({ISSUE_BASE}{number}) · {left} left", issues[number])
        for left, number in remaining
    ))


def rust_functions(revision):
    # Query the original tree. Searching HEAD would both miss renames and
    # accept tests introduced only after the cited revision.
    pattern = (r"^[[:space:]]*(pub(\([^)]+\))?[[:space:]]+)?"
               r"(async[[:space:]]+)?fn[[:space:]]+[[:alnum:]_]+")
    try:
        matches = subprocess.check_output(
            ["git", "grep", "--threads=2", "-h", "-o", "-E", pattern, revision, "--", "*.rs"],
            cwd=ROOT, encoding="utf-8",
        )
    except subprocess.CalledProcessError as error:
        raise ValueError(f"Cannot inspect Rust declarations at {revision}. "
                         "Check the revision and local Git history.") from error
    return {line.split()[-1] for line in matches.splitlines()}


def audit_references(rows, groups, report, lookup=rust_functions):
    """Check citations for earned groups. Existence alone cannot establish a pass."""
    by_revision = {}
    controls = set()
    names = set()
    count = 0
    for row in rows:
        locator = row["locator"]
        if groups.get(group_for(locator)) != "complete" and not (
            locator.startswith(("C-0603.temporal", "C-0603.trigger")) and row["stage"] in COMPLETE
        ):
            continue
        count += 1
        revision = row["revision"]
        refs = by_revision.setdefault(revision, {})
        for name in re.split(r"\s*[,/]\s*", row["test_or_related_control"].strip()):
            if name.startswith("CLI ") and name in report:
                controls.add(name)
            elif name.isidentifier():
                refs.setdefault(name, []).append(locator)
                names.add(name)
            else:
                raise ValueError(f"{locator} has an unknown reference {name!r}")
    for revision, refs in by_revision.items():
        missing = refs.keys() - lookup(revision)
        if missing:
            details = ", ".join(f"{name} ({', '.join(refs[name])})" for name in sorted(missing))
            raise ValueError(f"Missing Rust declarations at {revision} for {details}")
    return (f"Checked {count} rows from {len(by_revision)} revisions, "
            f"{len(names)} Rust function names and {len(controls)} documented CLI controls. "
            "This checks references only. No tests ran.")


def at_revision(revision):
    ledger = subprocess.check_output(
        ["git", "show", "--end-of-options", f"{revision}:{LEDGER}"],
        cwd=ROOT, encoding="utf-8",
    )
    return progress(csv.DictReader(io.StringIO(ledger)))


def history_table(snapshots, current):
    """Rescore each ledger with today's evidence rules and the same denominator."""
    lines = [
        "| Revision | Verified | Complete | Partial | Unverified | Change (points) |",
        "| --- | ---: | ---: | ---: | ---: | ---: |",
    ]
    previous = None
    for revision, groups in [*snapshots, ("Working tree", current)]:
        if revision == "Working tree" and groups == previous:
            break
        counts = Counter(groups.values())
        done, total = counts["complete"], len(groups)
        delta = "—"
        if previous is not None:
            gain = done - list(previous.values()).count("complete")
            delta = f"{100 * gain / total:+.1f}" if gain else "0.0"
        lines.append(f"| {revision} | {done / total:.1%} | {done}/{total} | "
                     f"{counts['partial']} | {counts['unverified']} | {delta} |")
        previous = groups
    return "\n".join(lines)


def ledger_history():
    revisions = subprocess.check_output(
        ["git", "log", "--first-parent", "--reverse", "--format=%H",
         f"{START}..HEAD", "--", str(LEDGER)],
        cwd=ROOT, encoding="utf-8",
    ).splitlines()
    for revision in [START, *revisions]:
        yield revision[:10], at_revision(revision)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--case", action="append", default=[], metavar="ID",
                        help="inspect a group by locator, e.g. C-0559 or C-0559.1")
    parser.add_argument("--audit-references", action="store_true",
                        help="check credited references in Git history and the migration report")
    parser.add_argument("--since", metavar="REV", help="compare with an earlier ledger")
    parser.add_argument("--history", action="store_true", help="show coverage at each ledger revision")
    parser.add_argument("--by-outcome", action="store_true",
                        help="count completed requirements by observed outcome, allowing overlap")
    parser.add_argument("--by-section", action="store_true", help="show the work list by area")
    parser.add_argument("--by-issue", action="store_true", help="rank issues by groups remaining")
    parser.add_argument("--remaining", action="store_true", help="list requirements for open groups")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--write", action="store_true", help="update the work list")
    mode.add_argument("--check", action="store_true", help="fail if the work list is stale")
    args = parser.parse_args()
    with (ROOT / LEDGER).open(encoding="utf-8", newline="") as stream:
        rows = list(csv.DictReader(stream))
    current = progress(rows)
    table = section_table(rows, current)
    print(score(current))
    temporal = temporal_score(rows)
    print(temporal)
    activation = activation_score(rows)
    print(activation)
    if args.audit_references:
        try:
            report = (ROOT / LEDGER).with_suffix(".md").read_text(encoding="utf-8")
            print(audit_references(rows, current, report))
        except ValueError as error:
            parser.error(str(error))
    for locator in args.case:
        try:
            print(case_report(rows, current, locator))
        except ValueError as error:
            parser.error(str(error))
    if args.by_outcome:
        print(outcome_table(rows, current))
    if args.by_section:
        print(table)
    if args.by_issue:
        print(issue_table(rows, current))
    if args.remaining:
        print(remaining_table(rows, current))
    if args.history:
        try:
            print(history_table(ledger_history(), current))
        except subprocess.CalledProcessError:
            parser.error(f"History requires the ledger commits from {START[:10]} to HEAD")
    if args.since:
        previous = at_revision(args.since)
        print(f"At {args.since}  {score(previous)}")
        gain = list(current.values()).count("complete") - list(previous.values()).count("complete")
        unit = "group" if abs(gain) == 1 else "groups"
        print(f"Change  {gain:+d} {unit} ({100 * gain / len(current):+.1f} percentage points)")
        for name in sorted(current):
            if previous[name] != current[name]:
                print(f"{name}  {previous[name]} → {current[name]}")
    if args.write or args.check:
        plan = PLAN.read_text(encoding="utf-8")
        updated, matches = re.subn(
            r"(?<=<!-- draft16-progress -->\n)[^\n]+", score(current), plan
        )
        if matches != 1:
            parser.error("Expected exactly one work list progress marker")
        for marker, content in (
            ("temporal", temporal),
            ("activation", activation),
            ("outcomes", outcome_table(rows, current)),
            ("sections", table),
            ("issues", issue_table(rows, current)),
            ("remaining", remaining_table(rows, current)),
        ):
            updated, matches = re.subn(
                rf"(?s)(?<=<!-- draft16-{marker} -->\n).*?(?=\n<!-- /draft16-{marker} -->)",
                lambda _: content, updated,
            )
            if matches != 1:
                parser.error(f"Expected exactly one work list {marker} table")
        if plan != updated:
            if args.check:
                parser.error("Refresh with python3 scripts/draft16_progress.py --write")
            PLAN.write_text(updated, encoding="utf-8")


if __name__ == "__main__":
    main()
