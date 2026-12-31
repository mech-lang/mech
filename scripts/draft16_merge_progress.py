"""Show compiler milestones or measure production and standalone recovery."""

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
REPORT = Path("docs/design/measurements/draft16-platform.md")

# Sorted suite, test name and result at 75945b6f4c, with direct roots redirected.
BASELINE = "f5c33996a97ff504e6df05eeb8e49080b1c7766e975a3d19ce3f082b53f37e9a"

# First complete standalone run at b2f41ecb3c on the normal test stack.
STANDALONE_BASELINE = "8811d257fc2d2eb4e2bc0dc607a5915c3b6331a3fb7ce12aa4bae955011035cb"


def require_baseline(before, standalone):
    data = "".join(f"{k} {v}\n" for k, v in sorted(before.items()))
    expected = STANDALONE_BASELINE if standalone else BASELINE
    if hashlib.sha256(data.encode()).hexdigest() != expected:
        group = ("1,525-test standalone baseline from b2f41ecb3c" if standalone else
                 "1,560-test cutover baseline from 75945b6f4c")
        raise ValueError(f"expected the {group}")


def read_run(text):
    results = {}
    for section in re.split(r"^     Running ", text, flags=re.M)[1:]:
        suite = section.split(" ", 1)[0]
        summary = re.search(
            r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;"
            r" 0 measured; 0 filtered out;", section, re.M
        )
        if summary is None:
            raise ValueError(f"{suite} is incomplete or filtered")
        counts = Counter()
        for name, status in re.findall(r"^test (.*?) \.\.\. (ok|FAILED|ignored)\b", section, re.M):
            key = f"{suite}:{name}"
            if key in results:
                raise ValueError(f"duplicate result for {key}")
            results[key] = status
            counts[status] += 1
        if tuple(counts[k] for k in ("ok", "FAILED", "ignored")) != tuple(map(int, summary.groups())):
            raise ValueError(f"{suite} result counts differ from the Cargo summary")
    if not results:
        raise ValueError("no test results")
    return results


def compare(before, after):
    original = {k for k, status in before.items() if status == "FAILED"}
    recovered = {k for k in original if after.get(k) == "ok"}
    failures = {k for k, status in after.items() if status == "FAILED"}
    return {
        "original": len(original),
        "recovered": sorted(recovered),
        "remaining": sorted(original - recovered),
        "new_failures": sorted(failures - original),
        "missing": sorted(before.keys() - after.keys()),
        "ignored": sorted(k for k, status in after.items() if status == "ignored"),
        "passed": sum(status == "ok" for status in after.values()),
        "failed": len(failures),
    }


def open_by_suite(result):
    """A missing or ignored baseline test still needs a passing result."""
    unresolved = set(result["remaining"]).union(
        result["new_failures"], result["missing"], result["ignored"]
    )
    suites = Counter(key.partition(":")[0] for key in unresolved)
    return dict(sorted(suites.items(), key=lambda item: (-item[1], item[0])))


def checkpoint(report):
    """Use the published milestone table as the single checkpoint record."""
    start = "## Compiler merge tracker\n"
    end = "<!-- end compiler merge tracker -->"
    if report.count("\n" + start) != 1 or report.count(end) != 1:
        raise ValueError("expected one compiler merge tracker")
    body, marker, _ = report.split("\n" + start, 1)[1].partition(end)
    if not marker:
        raise ValueError("missing compiler tracker end marker")
    revision = re.search(r"^\*\*Tested compiler\*\* · `([0-9a-f]{10,40})`", body, re.M)
    header = "| Milestone | Previous | Current | Finish line |"
    if not revision or "**Next**" not in body or header not in body:
        raise ValueError("the compiler tracker needs a tested revision, next step and milestones")
    return revision[1], body.strip()


def source_status(revision):
    """Compare the checkout to the tested code, including untracked source files."""
    paths = ["src", "hosts", "libraries", "tests", "Cargo.toml", "Cargo.lock", "build.rs",
             ".cargo", "vendor", "include", "proptest-regressions", "rust-toolchain.toml"]
    try:
        tracked = subprocess.run(
            ["git", "diff", "--quiet", revision, "--", *paths], cwd=ROOT, stderr=subprocess.PIPE
        )
        if tracked.returncode not in (0, 1):
            return "Unable to compare this checkout with the tested revision."
        added = subprocess.check_output(
            ["git", "ls-files", "--others", "--exclude-standard", "--", *paths],
            cwd=ROOT, stderr=subprocess.PIPE,
        )
    except (OSError, subprocess.CalledProcessError):
        return "Unable to compare this checkout with the tested revision."
    if tracked.returncode or added:
        return "Source changes relative to " + revision + ". The results below apply to that tested revision."
    return "Compiler sources match " + revision + "."


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", nargs="?", type=Path)
    parser.add_argument("current", nargs="?", type=Path)
    parser.add_argument("--status", action="store_true",
                        help="show milestones, next test and source changes since the checkpoint")
    parser.add_argument("--standalone", action="store_true",
                        help="compare the complete standalone experiment against its own baseline")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    if args.status:
        if args.baseline or args.current or args.json or args.standalone:
            parser.error("--status reads the published checkpoint by itself")
        try:
            revision, body = checkpoint((ROOT / REPORT).read_text(encoding="utf-8"))
        except (OSError, ValueError) as exc:
            parser.error(str(exc))
        print(source_status(revision), end="\n\n")
        # Keep issue numbers and revision labels readable on narrow terminals.
        body = re.sub(r"\[([^\]\n]+)\]\(https://github\.com/[^)\n]+\)", r"\1", body)
        print(body.replace("**", "").replace("`", ""))
        return
    if not args.baseline or not args.current:
        parser.error("provide --status or both baseline and current logs")
    try:
        before = read_run(args.baseline.read_text())
        require_baseline(before, args.standalone)
        result = compare(before, read_run(args.current.read_text()))
    except (OSError, ValueError) as exc:
        parser.error(str(exc))
    if args.standalone:
        result["open_by_suite"] = open_by_suite(result)
    if args.json:
        print(json.dumps(result, indent=2))
        return
    n, total = len(result["recovered"]), result["original"]
    if args.standalone:
        print(f"Standalone experiment · {n}/{total} original failures fixed")
        for suite, count in result["open_by_suite"].items():
            print(f"  {suite} · {count} unresolved")
    else:
        print(f"Regression recovery · {n}/{total} original failures fixed ({n/total:.1%})")
    print(f"{result['passed']} passed · {result['failed']} failed · "
          f"{len(result['new_failures'])} new failures · {len(result['missing'])} missing · "
          f"{len(result['ignored'])} ignored")


if __name__ == "__main__":
    main()
