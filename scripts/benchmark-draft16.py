#!/usr/bin/env python3
"""Run the paired resident probe, save its raw CSV and summarize paired samples."""

import argparse
import csv
from pathlib import Path
import statistics
import subprocess

ROOT = Path(__file__).resolve().parents[1]
CASES = ("Limited", "Open", "Plain", "Meters", "Mixed")


def measure(binary, repeats):
    rows = []
    for run in range(1, repeats + 1):
        # Alternate between measuring with a fixed kernel and the production
        # optimization switch first. The Rust probe alternates each pair.
        modes = [[], ["--full"]]
        if run % 2 == 0:
            modes.reverse()
        for args in modes:
            output = subprocess.check_output([binary, *args], cwd=ROOT, text=True)
            batch = list(csv.DictReader(output.splitlines()))
            if len(batch) != 2 * len(CASES):
                raise ValueError("incomplete benchmark run")
            rows.extend({"run": str(run), **row} for row in batch)
    return rows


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
    parser.add_argument("csv", type=Path, help="path for raw results")
    parser.add_argument("--read", action="store_true", help="summarize a saved CSV without running")
    parser.add_argument("--repeats", type=int, default=3, help="processes per comparison")
    parser.add_argument("--binary", type=Path, default=ROOT / "target/release/examples/draft16_measure")
    args = parser.parse_args()
    if args.read:
        with args.csv.open(newline="") as source:
            rows = list(csv.DictReader(source))
    else:
        if args.repeats < 1:
            parser.error("--repeats must be positive")
        rows = measure(args.binary.resolve(), args.repeats)
        with args.csv.open("w", newline="") as output:
            writer = csv.DictWriter(output, fieldnames=rows[0], lineterminator="\n")
            writer.writeheader()
            writer.writerows(rows)
    summarize(rows)


if __name__ == "__main__":
    main()
