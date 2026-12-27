#!/usr/bin/env python3
"""Recalculate the archived pre-graph measurements from raw paired samples."""

import argparse
import csv
from pathlib import Path
import statistics

CASES = ("Limited", "Open", "Plain", "Meters", "Mixed")


def spread(values):
    q1, mid, q3 = statistics.quantiles(values, n=4, method="inclusive")
    return f"{mid/1000:.2f} [{q1/1000:.2f}, {q3/1000:.2f}]"


def summarize(rows):
    print("| Comparison | Case | Off µs [IQR] | On µs [IQR] | Median paired change | Faster pairs |")
    print("| --- | --- | ---: | ---: | ---: | ---: |")
    runs = sorted({r["run"] for r in rows}, key=int)
    if not runs:
        raise ValueError("no samples")
    for mode in ("fixed-kernel", "full"):
        for case in CASES:
            pairs = []
            for run in runs:
                group = [r for r in rows if (r["comparison"], r["case"], r["run"]) == (mode, case, run)]
                group.sort(key=lambda r: r["optimized"])
                if [r["optimized"] for r in group] != ["false", "true"]:
                    raise ValueError(f"missing or repeated pair for {mode} {case} run {run}")
                if group[0]["turns_per_sample"] != group[1]["turns_per_sample"]:
                    raise ValueError("mismatched turns per sample")
                off, on = [list(map(int, r["raw_ns_per_turn"].split())) for r in group]
                if len(off) != len(on) or not off or min(off + on) <= 0:
                    raise ValueError("invalid sample set")
                pairs.extend(zip(off, on))
            off, on = zip(*pairs)
            change = statistics.median((b - a) / a for a, b in pairs)
            wins = sum(b < a for a, b in pairs)
            print(f"| {mode} | {case} | {spread(off)} | {spread(on)} | {change:+.1%} | {wins}/{len(pairs)} |")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("csv", type=Path, help="path to archived measurements")
    args = parser.parse_args()
    with args.csv.open(newline="") as source:
        rows = list(csv.DictReader(source))
    summarize(rows)


if __name__ == "__main__":
    main()
