"""Count fully evidenced Draft 16 groups in the public Platform ledger."""

import argparse
import csv
import hashlib
import io
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
LEDGER = Path("docs/design/measurements/draft16-platform.csv")
PLAN = ROOT / "docs/design/draft16-implementation-plan.md"
# SHA-256 of the sorted, LF-separated original locator IDs at 7e6bf7f6fa.
# Changes to the scope need an explicit rebaseline, even at the same count.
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
COMPLETE = {
    "published", "compile rejection", "turn abort", "required admission rejection",
    "published and compile rejection", "published and turn abort",
    "compile rejection and turn abort", "published, compile rejection and turn abort",
    "regression passed",
}


def progress(rows):
    groups = {}
    seen = set()
    for row in rows:
        name = row["locator"]
        if not name or name in seen:
            raise ValueError(f"Missing or duplicate locator {name!r}")
        seen.add(name)
        parent = name.split(".", 1)[0]
        if parent.startswith("P-") or parent in EXCLUDED:
            continue
        stage = row["stage"]
        if stage in COMPLETE:
            if (not row["test_or_related_control"].strip() or not row["evidence"].strip()
                    or not re.fullmatch(r"[0-9a-f]{10,40}", row["revision"])):
                raise ValueError(f"{name} needs a test, observation and revision")
        elif stage not in {"partial", "core planner", "unverified"}:
            raise ValueError(f"{name} has unknown stage {stage!r}")
        groups.setdefault(SETUP.get(parent, parent), set()).add(stage)

    original = {name for name in seen if "." not in name and not name.startswith("P-")}
    digest = hashlib.sha256("\n".join(sorted(original)).encode()).hexdigest()
    if digest != BASELINE or groups.keys() != original - EXCLUDED - SETUP.keys():
        raise ValueError("Original locator set changed or subcase has no parent")
    return {
        name: ("complete" if stages <= COMPLETE else
               "unverified" if stages == {"unverified"} else "partial")
        for name, stages in groups.items()
    }


def score(groups):
    done = list(groups.values()).count("complete")
    partial = list(groups.values()).count("partial")
    total = len(groups)
    return (f"**{done / total:.1%} verified** · {done} of {total} groups complete · "
            f"{partial} partial · {total - done - partial} unverified")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--since", metavar="REV", help="compare with an earlier ledger")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--write", action="store_true", help="update the work list")
    mode.add_argument("--check", action="store_true", help="fail if the work list is stale")
    args = parser.parse_args()
    with (ROOT / LEDGER).open(encoding="utf-8", newline="") as stream:
        current = progress(csv.DictReader(stream))
    print(score(current))
    if args.since:
        old = subprocess.check_output(
            ["git", "show", "--end-of-options", f"{args.since}:{LEDGER}"],
            cwd=ROOT, encoding="utf-8",
        )
        previous = progress(csv.DictReader(io.StringIO(old)))
        print(f"At {args.since}  {score(previous)}")
        gain = list(current.values()).count("complete") - list(previous.values()).count("complete")
        print(f"Change  {gain:+d} groups ({100 * gain / len(current):+.1f} percentage points)")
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
        if plan != updated:
            if args.check:
                parser.error("Refresh with python3 scripts/draft16_progress.py --write")
            PLAN.write_text(updated, encoding="utf-8")


if __name__ == "__main__":
    main()
