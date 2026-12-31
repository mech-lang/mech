#!/usr/bin/env python3
"""Collect or summarize alternating, paired resident GPS/IMU turn profiles.

python3 scripts/profile-gps-imu.py collect ./before ./after --samples 31 > turns.csv
python3 scripts/profile-gps-imu.py report turns.csv
"""
import argparse
import csv
import subprocess
import sys
from collections import Counter
from statistics import median


LEGACY = ("admission", "grants", "validation", "scheduling", "planning", "history",
          "filter", "execution", "staging", "publication", "delivery", "other")
PLANNING = ("footprint", "derivation", "refinement")
PHASES = (*LEGACY[:4], *PLANNING, *LEGACY[5:])
EVENTS = ("imu-only", "gps-empty", "gps-none", "gps-alternating", "both-inverse",
          "gps-full", "both-full", "gps-peak", "both-abort", "both-retry",
          "imu-held", "gps-short")
METRICS = ("ns", "requests", "bytes")


def fields_for(phases):
    return ["backend", "mode", "sample", "event", "committed", "turn_ns",
            *(f"{phase}_{metric}" for phase in phases for metric in METRICS)]


def order(sample):
    return ("before", "after") if sample % 2 else ("after", "before")


def read_turns(rows, sample, variant, phases=PHASES):
    """Check event order, the aborted prefix and exclusive accounting."""
    fields = fields_for(phases)
    turns = {}
    for event in EVENTS:
        record = next(rows, None)
        if not record or len(record) != len(fields):
            raise ValueError(f"missing or malformed {variant} {sample} {event}")
        expected = ["resident", "on", str(sample), event, str(int(event != "both-abort"))]
        if record[:5] != expected:
            raise ValueError(f"{variant} expected {expected}, received {record[:5]}")
        costs = Counter(dict(zip(fields[5:], map(int, record[5:]))))
        for metric in METRICS:
            total = sum(costs[f"{phase}_{metric}"] for phase in phases)
            if metric == "ns" and (total != costs["turn_ns"] or not total):
                raise ValueError(f"invalid phase times for {variant} {sample} {event}")
            costs[f"turn_{metric}"] = total
            if phases == PHASES:
                costs[f"planning_{metric}"] = sum(costs[f"{p}_{metric}"] for p in PLANNING)
        if min(costs.values()) < 0:
            raise ValueError("negative profile counter")
        turns[event] = costs
    return turns


def collect(args):
    if args.samples < 1:
        raise ValueError("at least one pair required")
    out = csv.writer(sys.stdout, lineterminator="\n")
    phases = None
    for sample in range(1, args.samples + 1):
        for variant in order(sample):
            raw = subprocess.check_output(
                [getattr(args, variant), "--profile", "--backend", "resident",
                 "--mode", "on", "--samples", "1"], text=True)
            fields, *rows = csv.reader(raw.splitlines())
            if phases is None:
                phases = LEGACY if fields == fields_for(LEGACY) else PHASES
                out.writerow(["variant", *fields_for(phases)])
            if fields != fields_for(phases) or len(rows) != len(EVENTS):
                raise ValueError("unexpected or mixed profile formats")
            read_turns(iter(rows), 1, variant, phases)
            for row in rows:
                row[2] = sample
                out.writerow([variant, *row])
        sys.stdout.flush()


def report(args):
    with open(args.csv, newline="") as source:
        header, *rows = csv.reader(source)
    size = 2 * len(EVENTS)
    phases = LEGACY if header == ["variant", *fields_for(LEGACY)] else PHASES
    if header != ["variant", *fields_for(phases)] or not rows or len(rows) % size:
        raise ValueError("expected complete paired profiles")
    runs = {"before": [], "after": []}
    for start in range(0, len(rows), size):
        sample = start // size + 1
        for index, variant in enumerate(order(sample)):
            first = start + index * len(EVENTS)
            block = rows[first:first + len(EVENTS)]
            if not all(row and row[0] == variant for row in block):
                raise ValueError(f"unexpected variant order in pair {sample}")
            turns = read_turns((row[1:] for row in block), sample, variant, phases)
            turns["replay"] = sum(turns.values(), Counter())
            runs[variant].append(turns)

    def show(label, event, phase):
        def values(metric):
            return [[turns[event][f"{phase}_{metric}"] for turns in group]
                    for group in runs.values()]

        before, after = values("ns")
        pairs = [(a, b) for a, b in zip(before, after) if a > 0]
        change = (f"{median(100 * (b - a) / a for a, b in pairs):+.2f}%"
                  if len(pairs) == len(before) else "—")
        faster = sum(b < a for a, b in zip(before, after))
        cost = [" → ".join(f"{median(v):,.0f}" for v in values(metric))
                for metric in ("requests", "bytes")]
        print(f"| {label} | {median(before)/1000:.3f} | {median(after)/1000:.3f} | "
              f"{change} | {faster}/{len(before)} | {cost[0]} | {cost[1]} |")

    for dimension in ("Phase", "Event"):
        print(f"| {dimension} | Before µs | After µs | Paired change | Faster pairs | "
              "Allocation requests | Requested bytes |")
        print("|---|---:|---:|---:|---:|---:|---:|")
        if dimension == "Phase":
            for phase in phases:
                show(phase, "replay", phase)
                if phase == PLANNING[-1]:
                    show("Planning subtotal", "replay", "planning")
        else:
            for event in EVENTS:
                show(event, event, "turn")
        show("replay", "replay", "turn")
        print()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(required=True)
    capture = commands.add_parser("collect", help="run two profile-enabled binaries")
    capture.add_argument("before")
    capture.add_argument("after")
    capture.add_argument("--samples", type=int, default=31)
    capture.set_defaults(run=collect)
    summary = commands.add_parser("report", help="validate and summarize a paired CSV")
    summary.add_argument("csv")
    summary.set_defaults(run=report)
    args = parser.parse_args()
    args.run(args)
