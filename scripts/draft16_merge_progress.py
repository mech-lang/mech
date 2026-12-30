"""Compare complete Cargo test logs for the Draft 16 compiler cutover."""

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re

# Sorted suite, test name and result at 75945b6f4c, with direct roots redirected.
BASELINE = "f5c33996a97ff504e6df05eeb8e49080b1c7766e975a3d19ce3f082b53f37e9a"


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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("current", type=Path)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    try:
        before = read_run(args.baseline.read_text())
        data = "".join(f"{k} {v}\n" for k, v in sorted(before.items()))
        if hashlib.sha256(data.encode()).hexdigest() != BASELINE:
            parser.error("expected the 1,560-test cutover baseline from 75945b6f4c")
        result = compare(before, read_run(args.current.read_text()))
    except (OSError, ValueError) as exc:
        parser.error(str(exc))
    if args.json:
        print(json.dumps(result, indent=2))
        return
    n, total = len(result["recovered"]), result["original"]
    print(f"Compiler merge · {n}/{total} original failures fixed ({n/total:.1%})")
    print(f"{result['passed']} passed · {result['failed']} failed · "
          f"{len(result['new_failures'])} new failures · {len(result['missing'])} missing · "
          f"{len(result['ignored'])} ignored")


if __name__ == "__main__":
    main()
