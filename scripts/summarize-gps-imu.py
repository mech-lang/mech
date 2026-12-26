#!/usr/bin/env python3
"""Check complete, paired GPS/IMU replays and print Markdown tables."""
import argparse
import csv
from collections import defaultdict
from statistics import median, quantiles

BACKENDS = ("interpreter", "resident", "native", "gpu")
PASSES = ("folding", "tagging", "capacity", "history", "staging", "lanes")
MODES = ("off", "baseline", *PASSES, "on")
EVENTS = ("imu-only", "gps-empty", "gps-none", "gps-alternating", "both-inverse",
          "gps-full", "both-full", "gps-peak", "both-abort", "both-retry",
          "imu-held", "gps-short")
OBSERVATIONS = ("filter_emitted", "staged_actions", "delivered_actions",
                "payload_bytes", "retained_bytes")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    runs = defaultdict(list)
    observations = {}
    with open(path, encoding="utf-8", newline="") as f:
        for row in csv.DictReader(f):
            key = row.pop("backend"), row.pop("mode"), int(row.pop("sample"))
            event = row.pop("event")
            data = {k: int(v) for k, v in row.items()}
            require(all(v >= 0 for v in data.values()), f"negative count at {key}")
            require(event in EVENTS and len(runs[key]) == EVENTS.index(event),
                    f"duplicate or out of order {key} {event}")
            result = tuple(data[k] for k in OBSERVATIONS)
            require(observations.setdefault(event, result) == result,
                    f"inconsistent observation at {key} {event}")
            runs[key].append(data)
    samples = range(1, 1 + max(s for _, _, s in runs))
    require(set(runs) == {(b, m, s) for b in BACKENDS for m in MODES for s in samples},
            "need the complete --backend all matrix")
    totals = {}
    for key, rows in runs.items():
        backend, mode, _ = key
        require(len(rows) == len(EVENTS), f"missing event at {key}")
        total = {k: sum(r[k] for r in rows) for k in rows[0]}
        for k in ("load_ns", "folded_initializers"):
            require(len({r[k] for r in rows}) == 1, f"load varies within {key}")
            total[k] = rows[0][k]
        require(total["turn_ns"] > 0 and total["load_ns"] > 0, f"empty timing at {key}")
        require(max(r["retained_bytes"] for r in rows) == 6480, f"wrong peak at {key}")
        active = set(PASSES) if mode == "on" else {mode}
        kernels = backend != "interpreter"
        expected = dict(
            tagged_products=4329 * ("tagging" in active),
            folded_initializers=int("folding" in active),
            filter_growths=51 * ("capacity" not in active),
            filter_reserved=6493 * ("capacity" in active),
            history_bytes_copied=39222 * ("history" not in active),
            history_bytes_shared=39222 * ("history" in active),
            reserved_slots=10 * ("staging" in active),
            commit_moves=9 * ("staging" not in active),
            queue_growths=10 * ("staging" not in active),
            dispatched_lanes=63 * kernels,
            hoisted_lanes=36 * (kernels and "lanes" in active),
            filter_emitted=4329, staged_actions=10, delivered_actions=9, payload_bytes=27,
        )
        for k, count in expected.items():
            require(total[k] == count, f"{key} {k} expected {count}, observed {total[k]}")
        totals[key] = total
    return totals, samples


def interval(values):
    if len(values) < 2:
        return f"{values[0]:.2f}"
    lo, _, hi = quantiles(values, n=4, method="inclusive")
    return f"{median(values):.2f} [{lo:.2f}, {hi:.2f}]"


def report(totals, samples):
    def values(mode, k, scale=1):
        return [totals[b, mode, s][k] / scale for s in samples]

    def paired(mode, control, k):
        return [(new / old - 1) * 100
                for new, old in zip(values(mode, k), values(control, k))]

    def delta(mode, control, k):
        return median([n - o for n, o in zip(values(mode, k), values(control, k))])

    print(f"Each cell uses {len(samples)} paired replays. Time intervals show the middle 50%.\n")
    print("| Backend | Off ms | On ms | Paired time change | Faster pairs | Requested MiB off → on |")
    print("|---|---:|---:|---:|---:|---:|")
    for b in BACKENDS:
        times = [interval(values(m, "turn_ns", 1e6)) for m in ("off", "on")]
        changes = paired("on", "off", "turn_ns")
        mb = " → ".join(f"{median(values(m, 'requested_bytes', 2**20)):.2f}" for m in ("off", "on"))
        print(f"| {b} | {' | '.join(times)} | {median(changes):+.1f}% | "
              f"{sum(x < 0 for x in changes)}/{len(samples)} | {mb} |")
    print("\n| Backend | Off ms | Kernel alone ms | Paired change % | Faster pairs | Δ requests | Δ bytes |")
    print("|---|---:|---:|---:|---:|---:|---:|")
    for b in BACKENDS:
        d = paired("baseline", "off", "turn_ns")
        print(f"| {b} | {median(values('off','turn_ns',1e6)):.2f} | "
              f"{median(values('baseline','turn_ns',1e6)):.2f} | {interval(d)} | "
              f"{sum(x < 0 for x in d)}/{len(samples)} | "
              f"{delta('baseline','off','allocation_requests'):+,.0f} | "
              f"{delta('baseline','off','requested_bytes'):+,.0f} |")
    print("\n| Backend | Pass | Baseline ms | Pass ms | Paired change % | Faster pairs | Δ requests | Δ bytes |")
    print("|---|---|---:|---:|---:|---:|---:|---:|")
    for b in BACKENDS:
        for m in (*PASSES, "on"):
            d = paired(m, "baseline", "turn_ns")
            print(f"| {b} | {m} | {median(values('baseline','turn_ns',1e6)):.2f} | "
                  f"{median(values(m,'turn_ns',1e6)):.2f} | {interval(d)} | "
                  f"{sum(x < 0 for x in d)}/{len(samples)} | "
                  f"{delta(m,'baseline','allocation_requests'):+,.0f} | "
                  f"{delta(m,'baseline','requested_bytes'):+,.0f} |")
    print("\n| Backend | Load off ms | Load on ms | Baseline ms | Folding ms | Paired folding change % |")
    print("|---|---:|---:|---:|---:|---:|")
    for b in BACKENDS:
        times = [interval(values(m, "load_ns", 1e6)) for m in ("off", "on", "baseline", "folding")]
        print(f"| {b} | {' | '.join(times)} | {interval(paired('folding','baseline','load_ns'))} |")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("csv")
    report(*read(parser.parse_args().csv))
