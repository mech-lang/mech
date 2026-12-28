#!/usr/bin/env python3
"""Check an archived proof comparison or collect the same receipts from a new run."""
import argparse
from collections import Counter
import gzip
import json
import math
from pathlib import Path
import random
import runpy
from statistics import median

HERE = Path(__file__).resolve().parent
timing = runpy.run_path(str(HERE / "benchmark-polybench-proofs.py"))
transfer = runpy.run_path(str(HERE / "test-polybench-proof-transfer.py"))
gates = runpy.run_path(str(HERE / "polybench-proof-ablation.py"))["GATES"]
check, read = timing["check"], timing["read"]
FILES = (
    "ablation/objects.json", "final/objects.json", "published-final-variants/results.json",
    "final-variants/results.json", "frozen-small/results.json", "final-small/results.json",
    "timing/plan.json", "timing/observations.json", "timing/ratios.json",
)


def schedule_evidence(root):
    evidence = {}
    for name, marker in transfer["MARKERS"].items():
        for arm, path in (("published", root / "ablation" / name / "enabled"),
                          ("disabled", root / "ablation" / name / "all"),
                          ("branch", root / "final" / name / "enabled")):
            meta = read(path / "original/entry.metadata.json")
            evidence.setdefault(name, {})[arm] = {
                "object": meta["object_sha256"], "marker": marker,
                "values": list(transfer["find"](meta, marker)),
            }
    return evidence


def paired_speedup(blocks):
    """Resample the previous and current workers together, sharing the same C control."""
    def estimate(indices):
        def estimate_arm(key):
            return median(value for i in indices for value in blocks[i][key])
        return 100 * (estimate_arm("previous") / estimate_arm("branch") - 1)

    rng = random.Random(timing["SEED"] + 1)
    indices = range(len(blocks))
    draws = sorted(estimate(rng.choices(indices, k=len(indices))) for _ in range(5000))
    return estimate(indices), draws[124], draws[4875]


def verify(records):
    check(set(records) - {"previous/objects.json"} == {*FILES, "schedules"}, "incomplete receipts")
    published = records["ablation/objects.json"]["cases"]
    branch = records["final/objects.json"]["cases"]
    previous = records.get("previous/objects.json", {}).get("cases")
    names = {c["name"] for c in read(timing["ROOT"] / timing["FIXTURE"] / "cases.json")["cases"]}
    check(published.keys() == branch.keys() == names and len(names) == 30, "suite mismatch")
    changes = {gate: [] for gate in gates}
    for name in sorted(names):
        arms = published[name]
        check(arms.keys() == {"enabled", "control", "all", *gates}, name)
        check(arms["control"] == arms["enabled"], (name, "diagnostic control"))
        bits = set()
        all_records = [*arms.values(), branch[name]["enabled"]]
        if previous:
            all_records.append(previous[name]["enabled"])
        for record in all_records:
            check(record["original"] == record["decoded"], (name, "decode"))
            for call in record["original"]["calls"].values():
                bits.add(call["liveout_sha256"])
        check(len(bits) == 1, (name, "output changed"))
        for gate in changes:
            if arms[gate] != arms["enabled"]:
                changes[gate].append(name)
                check(arms[gate] == arms["all"], (name, gate))
    print("Changed workers", changes)
    for name, marker in transfer["MARKERS"].items():
        for arm, receipts in (("published", published[name]["enabled"]),
                              ("disabled", published[name]["all"]),
                              ("branch", branch[name]["enabled"])):
            schedule = records["schedules"][name][arm]
            check(schedule["object"] == receipts["original"]["object"]
                  and schedule["marker"] == marker
                  and any(schedule["values"]) == (arm != "disabled"), (name, arm, marker))

    eligible = {label: flag for label, *_, flag in transfer["cases"]()}
    eligible.update({"rewrite-" + name: True for name, *_ in transfer["rewrites"]()})
    for filename in ("published-final-variants/results.json", "final-variants/results.json"):
        cases = records[filename]
        check(cases.keys() == eligible.keys(), filename)
        for name, forms in cases.items():
            result = forms["original"]
            check(result["exact"] and result == forms["decoded"], (filename, name))
            if filename.startswith("final-"):
                check(result["selected"] == eligible[name], (filename, name))
        print(filename, sum(forms["original"]["selected"] for forms in cases.values()), "selected")
    small = records["frozen-small/results.json"]
    other = records["final-small/results.json"]
    check(small.keys() == other.keys() == transfer["MARKERS"].keys(), "SMALL coverage")
    for name in small:
        for group in [small, other]:
            check(group[name]["original"] == group[name]["decoded"], (name, "SMALL decode"))
        check(small[name]["original"]["outputs"] == other[name]["original"]["outputs"],
              (name, "SMALL output changed"))
    print("SMALL cells", sum(case["original"]["cells"] for case in small.values()))

    plan = records["timing/plan.json"]
    observations = records["timing/observations.json"]
    blocks = timing["BLOCKS"]
    check(plan["blocks"] == blocks and plan["seed"] == timing["SEED"], "wrong protocol")
    check(set(observations) == set(timing["LANES"]), "timing boundaries")
    for lane, rows in observations.items():
        check(rows.keys() == names, lane)
        for name, row in rows.items():
            pinned = plan["cases"][lane][name]
            hashes, refs = row["worker_sha256"], row["worker_refs"]
            check(hashes == pinned["worker_sha256"] and refs == pinned["worker_refs"], name)
            workers = {**published[name], "branch": branch[name]["enabled"]}
            if previous:
                workers["previous"] = previous[name]["enabled"]
            check(refs.keys() == workers.keys(), (name, "unmatched receipts"))
            for key, forms in workers.items():
                check(hashes[refs[key]] == forms["original"]["calls"][lane]["worker_sha256"],
                      (name, lane, key))
            check(len(row["observations"]) == len(row["orders"]) == blocks, name)
            count = len(hashes) * (2 if len(hashes) < 4 else 1)
            for samples, orders in zip(row["observations"], row["orders"]):
                check(len(orders) == count and samples.keys() == hashes.keys(), name)
                for order in orders:
                    check(sorted(order) == sorted(hashes), name)
                for position in zip(*orders):
                    check(set(Counter(position).values()) == {count // len(hashes)}, name)
                for group in samples.values():
                    check(len(group) == count and all(0 < x < math.inf for x in group), name)
            if "previous" in hashes:
                point, lo, hi = paired_speedup(row["observations"])
                print(name, lane, f"speedup {point:+.1f}% [{lo:+.1f}%, {hi:+.1f}%]")
    check(timing["summarize"](observations) == records["timing/ratios.json"], "ratio mismatch")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--collect", type=Path, help="create archive from this experiment directory")
    args = parser.parse_args()
    if args.collect:
        records = {path: read(args.collect / path) for path in FILES}
        if (args.collect / "previous/objects.json").is_file():
            records["previous/objects.json"] = read(args.collect / "previous/objects.json")
        records["schedules"] = schedule_evidence(args.collect)
        verify(records)
        raw = json.dumps(records, allow_nan=False, sort_keys=True, separators=(",", ":")).encode()
        with args.archive.open("xb") as output:
            output.write(gzip.compress(raw, mtime=0))
    else:
        verify(json.loads(gzip.decompress(args.archive.read_bytes())))
