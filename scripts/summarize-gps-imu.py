#!/usr/bin/env python3
"""Check and summarize complete, paired GPS/IMU graph or reference replays.

cargo run --release --locked -p mech-gpu --features gps-imu --bin draft16-gps-imu -- --backend all --samples 11 > graph.csv
python3 scripts/summarize-gps-imu.py graph.csv
"""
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
OBSERVATIONS = ("filter_emitted", "delivered_actions", "payload_bytes", "retained_bytes")
GRAPH_LOAD = ("compile_ns", "encode_ns", "load_ns", "bytecode_bytes", "graph_nodes", "constants")
# Independent trace expectations. Each pair is (input width, retained width).
# The abort executes a prefix of the turn but leaves the history unchanged.
WIDTHS = ((0, 0), (0, 0), (1080, 0), (1080, 540), (1080, 540), (1080, 1080),
          (1080, 1080), (1080, 1080), (5, 3), (5, 3), (0, 0), (3, 3))


def require(condition, message):
    if not condition:
        raise ValueError(message)


def check_graph(key, rows, active):
    backend, _, _ = key
    # Replays are measured after one full warm-up. The three previous
    # committed GPS widths are the final three successful GPS events.
    history = [3, 3, 1080]
    for event, (width, kept), row in zip(EVENTS, WIDTHS, rows):
        imu = int(not event.startswith("gps-"))
        gps = int(not event.startswith("imu-"))
        accepted = int(event != "both-abort")
        if gps and accepted:
            history = [kept, *history[:2]]
        batched = "lanes" in active
        kernel = backend != "interpreter"
        # A failing division is attempted, but has no completed result lane.
        completed = 9 * imu + gps * accepted
        plans = (3 if batched else 9) * imu + gps
        expected = dict(
            committed=accepted, staged_actions=gps, delivered_actions=gps * accepted,
            payload_bytes=3 * gps * accepted, retained_bytes=2 * sum(history),
            add_calls=imu, sub_calls=imu, mul_calls=imu, div_calls=gps,
            binary_plans=plans, hoisted_lanes=6 * imu * batched,
            dispatched_kernels=(plans - (1 - accepted)) * kernel,
            dispatched_lanes=completed * kernel, host_lanes=completed * (not kernel),
            filter_visited=width, filter_emitted=kept,
            filter_reserved=width * ("capacity" in active),
            filter_reservations=int(width > 0 and "capacity" in active),
        )
        if "packed_filters" in row:
            expected["packed_filters"] = gps * ("packed" in active)
        if "capacity" in active or not kept:
            expected["filter_growths"] = 0
            expected["filter_growth_slots"] = 0
        else:
            require(0 < row["filter_growths"] <= kept,
                    f"invalid unreserved filter growth count at {key} {event}")
        for field, count in expected.items():
            require(row[field] == count,
                    f"{key} {event} {field} expected {count}, observed {row[field]}")


def read(path, backends=BACKENDS):
    runs = defaultdict(list)
    observations = {}
    with open(path, encoding="utf-8", newline="") as f:
        reader = csv.DictReader(f)
        graph = "compile_ns" in (reader.fieldnames or ())
        packed = graph and "packed_filters" in reader.fieldnames
        modes = (*MODES, "packed", "prior") if packed else MODES
        fields = (*OBSERVATIONS, "committed" if graph else "staged_actions")
        for row in reader:
            key = row.pop("backend"), row.pop("mode"), int(row.pop("sample"))
            event = row.pop("event")
            data = {k: int(v) for k, v in row.items()}
            require(all(v >= 0 for v in data.values()), f"negative count at {key}")
            require(event in EVENTS and len(runs[key]) == EVENTS.index(event),
                    f"duplicate or out of order {key} {event}")
            result = tuple(data[k] for k in fields)
            require(observations.setdefault(event, result) == result,
                    f"inconsistent observation at {key} {event}")
            runs[key].append(data)
    require(runs, "empty GPS/IMU benchmark")
    samples = range(1, 1 + max(s for _, _, s in runs))
    require(set(runs) == {(b, m, s) for b in backends for m in modes for s in samples},
            "need the complete --backend all matrix")
    totals = {}
    artifacts = {}
    for key, rows in runs.items():
        backend, mode, _ = key
        require(len(rows) == len(EVENTS), f"missing event at {key}")
        total = {k: sum(r[k] for r in rows) for k in rows[0]}
        for k in (GRAPH_LOAD if graph else ("load_ns", "folded_initializers")):
            require(len({r[k] for r in rows}) == 1, f"load varies within {key}")
            total[k] = rows[0][k]
        require(total["turn_ns"] > 0 and total["load_ns"] > 0, f"empty timing at {key}")
        require(max(r["retained_bytes"] for r in rows) == 6480, f"wrong peak at {key}")
        active = set(PASSES) if mode in ("on", "prior") else {mode}
        if packed and mode == "on":
            active.add("packed")
        if graph:
            check_graph(key, rows, active)
            require(all(total[k] > 0 for k in GRAPH_LOAD), f"missing graph evidence at {key}")
            # Only tagging and the representation of history transfers
            # change the emitted graph. Keep the other comparisons matched.
            shape = ("tagging" in active, "history" in active)
            layout = tuple(total[k] for k in ("graph_nodes", "constants", "bytecode_bytes"))
            require(artifacts.setdefault(shape, layout) == layout, f"graph layout changed at {key}")
            totals[key] = total
            continue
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
    if graph:
        for tag in (False, True):
            require(artifacts[tag, True][0] < artifacts[tag, False][0],
                    "history pass did not reduce the graph")
        for hist in (False, True):
            require(artifacts[True, hist][1] < artifacts[False, hist][1],
                    "tagging pass did not remove the unit multiplier")
    return totals, samples


def interval(values):
    if len(values) < 2:
        return f"{values[0]:.2f}"
    lo, _, hi = quantiles(values, n=4, method="inclusive")
    return f"{median(values):.2f} [{lo:.2f}, {hi:.2f}]"


def report(totals, samples, backends=BACKENDS):
    def values(mode, k, scale=1):
        return [totals[b, mode, s][k] / scale for s in samples]

    def paired(mode, control, k):
        return [(new / old - 1) * 100
                for new, old in zip(values(mode, k), values(control, k))]

    def delta(mode, control, k):
        return median([n - o for n, o in zip(values(mode, k), values(control, k))])

    if len(samples) == 1:
        print("One paired replay per cell. Use repeated samples for timing comparisons.\n")
    else:
        print(f"Each cell uses {len(samples)} paired replays. Time intervals show the middle 50%.\n")
    print("| Backend | Off ms | On ms | Paired time change | Faster pairs | Requested MiB off → on |")
    print("|---|---:|---:|---:|---:|---:|")
    for b in backends:
        times = [interval(values(m, "turn_ns", 1e6)) for m in ("off", "on")]
        changes = paired("on", "off", "turn_ns")
        mb = " → ".join(f"{median(values(m, 'requested_bytes', 2**20)):.2f}" for m in ("off", "on"))
        print(f"| {b} | {' | '.join(times)} | {median(changes):+.1f}% | "
              f"{sum(x < 0 for x in changes)}/{len(samples)} | {mb} |")
    graph = "compile_ns" in next(iter(totals.values()))
    packed = "packed_filters" in next(iter(totals.values()))
    passes = (*PASSES, "packed") if packed else PASSES
    modes = (*MODES, "packed", "prior") if packed else MODES
    policy = "Baseline ms" if graph else "Kernel alone ms"
    print(f"\n| Backend | Off ms | {policy} | Paired change % | Faster pairs | Δ requests | Δ bytes |")
    print("|---|---:|---:|---:|---:|---:|---:|")
    for b in backends:
        d = paired("baseline", "off", "turn_ns")
        print(f"| {b} | {median(values('off','turn_ns',1e6)):.2f} | "
              f"{median(values('baseline','turn_ns',1e6)):.2f} | {interval(d)} | "
              f"{sum(x < 0 for x in d)}/{len(samples)} | "
              f"{delta('baseline','off','allocation_requests'):+,.0f} | "
              f"{delta('baseline','off','requested_bytes'):+,.0f} |")
    print("\n| Backend | Pass | Baseline ms | Pass ms | Paired change % | Faster pairs | Δ requests | Δ bytes |")
    print("|---|---|---:|---:|---:|---:|---:|---:|")
    for b in backends:
        for m in (*passes, "on"):
            d = paired(m, "baseline", "turn_ns")
            print(f"| {b} | {m} | {median(values('baseline','turn_ns',1e6)):.2f} | "
                  f"{median(values(m,'turn_ns',1e6)):.2f} | {interval(d)} | "
                  f"{sum(x < 0 for x in d)}/{len(samples)} | "
                  f"{delta(m,'baseline','allocation_requests'):+,.0f} | "
                  f"{delta(m,'baseline','requested_bytes'):+,.0f} |")
    if packed:
        print("\nPacked loop added to all previous passes. Both modes use the same graph.\n")
        print("| Backend | Prior ms | On ms | Paired change % | Faster pairs | Requests prior → on | Requested bytes prior → on |")
        print("|---|---:|---:|---:|---:|---:|---:|")
        for b in backends:
            d = paired("on", "prior", "turn_ns")
            def pair(field):
                return " → ".join(f"{median(values(m, field)):,.0f}" for m in ("prior", "on"))
            print(f"| {b} | {median(values('prior', 'turn_ns', 1e6)):.3f} | "
                  f"{median(values('on', 'turn_ns', 1e6)):.3f} | {interval(d)} | "
                  f"{sum(x < 0 for x in d)}/{len(samples)} | {pair('allocation_requests')} | "
                  f"{pair('requested_bytes')} |")
    if graph:
        print("\nMeasured work per trace, including the aborted prefix. "
              "Each comparison changes one pass from baseline.\n")
        print("| Backend | Filter growths baseline → capacity | Reserved elements | "
              "Occupied slots at growth baseline → capacity | "
              "Binary plans baseline → lanes | Completed dispatches baseline → lanes |")
        print("|---|---:|---:|---:|---:|---:|")
        for b in backends:
            def count(mode, field):
                return f"{median(values(mode, field)):,.0f}"

            def change(mode, field):
                return f"{count('baseline', field)} → {count(mode, field)}"

            print(f"| {b} | {change('capacity', 'filter_growths')} | "
                  f"{count('capacity', 'filter_reserved')} | {change('capacity', 'filter_growth_slots')} | "
                  f"{change('lanes', 'binary_plans')} | "
                  f"{change('lanes', 'dispatched_kernels')} |")
        print("\nCompilation, encoding and activation run once per trace. Each cell "
              "shows median milliseconds and median paired change against its control. "
              "Off is the control for baseline and on. All single passes use baseline.\n")
        print("| Backend | Mode | Compile ms | Encode ms | Load ms | Nodes | Constants | Bytecode bytes |")
        print("|---|---|---:|---:|---:|---:|---:|---:|")
        for b in backends:
            for m in modes:
                control = "baseline" if m in passes else "off"
                phases = []
                for k in ("compile_ns", "encode_ns", "load_ns"):
                    cell = f"{median(values(m, k, 1e6)):.3f}"
                    if m != "off":
                        cell += f" ({median(paired(m, control, k)):+.2f}%)"
                    phases.append(cell)
                row = totals[b, m, samples[0]]
                print(f"| {b} | {m} | {' | '.join(phases)} | {row['graph_nodes']} | "
                      f"{row['constants']} | {row['bytecode_bytes']} |")
        return

    print("\n| Backend | Load off ms | Load on ms | Baseline ms | Folding ms | Paired folding change % |")
    print("|---|---:|---:|---:|---:|---:|")
    for b in backends:
        times = [interval(values(m, "load_ns", 1e6)) for m in ("off", "on", "baseline", "folding")]
        print(f"| {b} | {' | '.join(times)} | {interval(paired('folding','baseline','load_ns'))} |")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("csv")
    parser.add_argument("--backend", choices=BACKENDS,
                        help="verify a single-backend capture, e.g. the resident reference run")
    args = parser.parse_args()
    selected = (args.backend,) if args.backend else BACKENDS
    report(*read(args.csv, selected), selected)
