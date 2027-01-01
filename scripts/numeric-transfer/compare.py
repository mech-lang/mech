#!/usr/bin/env python3
"""Qualify, measure and replay one fixed experiment with ordinary compact objects."""
import argparse
from hashlib import sha256
import json
import math
from pathlib import Path
import random
import runpy
from statistics import median
import struct

HERE = Path(__file__).resolve().parent
v = runpy.run_path(str(HERE.parent / "test-polybench-proof-transfer.py"))
h = v["helpers"]
ROOT, digest, check, run, read, write = (h[k] for k in ("ROOT", "digest", "check", "run", "read", "write"))
validator = h["module"](ROOT / "scripts/qualify-polybench-compact-call.py")
SEED = 521609
BLOCKS = 24
FLAGS = ["-O3", "-ffp-contract=off", "-fno-fast-math", "-std=gnu11"]
LANES = ("entry", "whole")


def control(case, dest):
    # Application sources are independent of the packet and compiled separately.
    dest.mkdir(parents=True)
    arrays = []
    definitions = []
    for name, value in case["inputs"].items():
        if name == "steps" or name == "span":
            continue
        n = len(arrays)
        arrays.append(f"a{n}")
        values = ",".join(float(x).hex() for x in value["values"])
        definitions.append(f"static const double a{n}[] = {{{values}}};")
    bits = ",".join("0x" + struct.pack(">d", val).hex() + "ULL" for val in case["expected"])
    definitions.extend([
        "static const double *const inputs[] = {" + ",".join(arrays) + "};",
        f'static const size_t steps = {case["inputs"]["steps"]["u64"]};',
        f'enum {{ OUTPUTS = {len(case["expected"])}, SCRATCH = {case["scratch"]} }};',
        "static const uint64_t expected[] = {" + bits + "};",
    ])
    (dest / "packet.h").write_text("\n".join(definitions))
    (dest / "kernel.c").write_text(case["c"])
    run(["clang", *FLAGS, "-I.", HERE / "control.c", "kernel.c", "-o", "worker"], dest)
    for lane in LANES:
        run([dest / "worker", lane], dest)
    return digest(dest / "worker")


def prepare(args):
    applications = runpy.run_path(str(HERE / "applications.py"))
    cases = applications["cases"]()
    if args.filter_diagnostic:
        cases = []
        for width in (18, 34, 50, 66):
            for runtime in (False, True):
                case = applications["filter_bank"](random.Random(192637+width),width)
                if runtime:
                    case["name"] += "-span"
                    case["inputs"]["span"] = {"u64":width}
                    case["mech"] = case["mech"].replace(
                        f", {width}u64, steps<u64>", ", span<u64>, steps<u64>")
                cases.append(case)
    drivers = {"reviewed": args.reviewed, "revised": args.revised,
               "diagnostic": args.ablation, "disabled": args.ablation}
    plan = {"drivers": {k: digest(p) for k, p in drivers.items()},
            "compiler": run(["clang", "--version"], ROOT).splitlines()[0],
            "flags": FLAGS, "blocks": BLOCKS, "seed": SEED, "cases": {}}
    args.out.mkdir(parents=True, exist_ok=False)
    for case in cases:
        name = case["name"]
        folder = args.out / name
        check(name not in plan["cases"], name)
        sha = control(case, folder / "c")
        src = folder / "input.mec"
        src.write_text(case["mech"])
        reference = sha256(b"".join(struct.pack(">d", x) for x in case["expected"])).hexdigest()
        record = plan["cases"][name] = dict(family=case["family"], mech=digest(src),
            c=digest(folder / "c/kernel.c"), control=sha, cells=len(case["expected"]),
            output=reference, shapes=case["shapes"], versions={})
        versions = record["versions"]
        cache = {}
        for version, driver in drivers.items():
            try:
                forms = {}
                for form in ("original", "decoded"):
                    dest = folder / version / form
                    flag = case["family"] if version == "disabled" else None
                    meta = v["emit"](ROOT, driver, dest, src, case, form, flag)
                    packets = validator.packets(case, meta, case["shapes"])
                    key = (meta["object_sha256"], sha256(packets.encode()).hexdigest())
                    marker = list(v["find"](meta, case["marker"]))
                    if key not in cache:
                        calls = v["qualify"](ROOT, dest, case, case["shapes"], packets, LANES)
                        check(all(calls[lane]["liveout_sha256"] == reference for lane in LANES),
                              (name, version, "oracle mismatch"))
                        cache[key] = (str(dest.relative_to(args.out)), calls)
                    worker, calls = cache[key]
                    forms[form] = dict(object=key[0], packets=key[1], marker=marker,
                                       worker=worker, calls=calls)
                check(forms["original"] == forms["decoded"], (name, version, "decode"))
                versions[version] = forms["original"]
            except Exception as exc:
                # Preserve failures as explicit missing arms, never successful samples.
                print(name, version, str(exc)[-1000:], flush=True)
                versions[version] = {"failed": True}
        check(versions["revised"] == versions["diagnostic"], (name, "ablation control"))
        print(name, [(k, val.get("object", "failed")[:10], bool(any(val.get("marker", []))))
                     for k, val in versions.items()], flush=True)
        write(args.out / "plan.json", plan)
    return plan


def workers(root, name, case, lane):
    result = {"C": ([root / name / "c/worker", lane], case["control"])}
    aliases = {}
    for arm in ("reviewed", "revised", "disabled"):
        record = case["versions"][arm]
        if record.get("failed"):
            continue
        sha = record["calls"][lane]["worker_sha256"]
        existing = next((k for k, (_, value) in result.items() if value == sha), None)
        aliases[arm] = existing or arm
        if not existing:
            args = ["sample"] if lane == "entry" else ["whole", "sample"]
            result[arm] = ([root / record["worker"] / lane, *args], sha)
    for cmd, sha in result.values():
        check(digest(cmd[0]) == sha, "changed worker")
    return result, aliases


def measure(args):
    plan = read(args.out / "plan.json")
    check(not (args.out / "observations.json").exists(), "already measured")
    check((plan["seed"], plan["blocks"]) == (SEED, BLOCKS), "protocol drift")
    records, jobs = {}, {}
    for name, case in plan["cases"].items():
        for lane in LANES:
            commands, refs = workers(args.out, name, case, lane)
            jobs[name, lane] = commands
            records.setdefault(name, {})[lane] = {"refs": refs, "samples": [], "orders": []}
    rng = random.Random(SEED)
    for block in range(BLOCKS):
        sequence = list(jobs)
        rng.shuffle(sequence)
        for name, lane in sequence:
            commands = jobs[name, lane]
            check(all(digest(cmd[0]) == sha for cmd, sha in commands.values()), "worker changed")
            roles = list(commands)
            rng.shuffle(roles)
            orders = [roles[i:]+roles[:i] for i in range(len(roles))]
            if len(roles) < 4:
                orders.extend([r[::-1] for r in orders])
            rng.shuffle(orders)
            sample = {role: [] for role in roles}
            case = plan["cases"][name]
            for order in orders:
                for role in order:
                    cmd = commands[role][0]
                    stdout = run(cmd, cmd[0].parent)
                    if role == "C":
                        sec = int(stdout.strip()) * 1e-9
                    else:
                        row = validator.validation(stdout, case["cells"], True)["actual"]
                        check(row["shapes"] == case["shapes"] and row["liveout_sha256"] == case["output"],
                              (name, role, "live output changed"))
                        sec = row["seconds"]
                    check(0 < sec < math.inf, (name, role, "invalid sample"))
                    sample[role].append(sec)
            record = records[name][lane]
            record["samples"].append(sample)
            record["orders"].append(orders)
        write(args.out / "observations.json", records)
        print(block + 1, "blocks complete", flush=True)
    write(args.out / "ratios.json", summarize(plan, records))


def summarize(plan, records):
    check(set(records) == set(plan["cases"]), "case mismatch")
    rng = random.Random(SEED + 1)
    draws = [rng.choices(range(BLOCKS), k=BLOCKS) for _ in range(5000)]
    result = {}
    for name, lanes in records.items():
        check(set(lanes) == set(LANES), "missing boundary")
        case = plan["cases"][name]
        versions = case["versions"]
        check(versions["revised"] == versions["diagnostic"], "diagnostic mismatch")
        for lane, record in lanes.items():
            data, refs = record["samples"], record["refs"]
            check(len(data) == len(record["orders"]) == BLOCKS, "incomplete blocks")
            for arm in ("reviewed", "revised", "disabled"):
                if versions[arm].get("failed"):
                    check(arm not in refs, "failed worker")
                    continue
                calls = versions[arm]["calls"][lane]
                check(calls["liveout_sha256"] == case["output"]
                      and calls["worker_sha256"] == versions[refs[arm]]["calls"][lane]["worker_sha256"],
                      "alias mismatch")
            for block, orders in zip(data, record["orders"]):
                n = len(block)
                repeats = 2 if n < 4 else 1
                check(set(block) == {"C", *refs.values()} and len(orders) == n*repeats, "missing sample")
                check(all(sorted(o) == sorted(block) for o in orders), "missing launch")
                for role, samples in block.items():
                    check(len(samples) == len(orders) and all(0 < s < math.inf for s in samples), "samples")
                    check(all(pos.count(role) == repeats for pos in zip(*orders)), "position imbalance")
            def metrics(indices):
                times = {k: median(v for i in indices for v in data[i][k]) for k in data[0]}
                ratios = {arm: times[ref] / times["C"] for arm, ref in refs.items()}
                if "revised" in ratios:
                    for arm in ("reviewed", "disabled"):
                        if arm in ratios:
                            ratios["speedup_over_" + arm] = 100 * (ratios[arm]/ratios["revised"] - 1)
                return ratios
            point = metrics(range(BLOCKS))
            samples = [metrics(d) for d in draws]
            summary = {}
            for metric in point:
                dist = sorted(s[metric] for s in samples)
                summary[metric] = [point[metric], dist[124], dist[4875]]
            result.setdefault(name, {})[lane] = summary
            print(name, lane, {k: round(v, 4) for k, v in point.items()})
    return result


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("action", choices=["prepare", "measure", "verify"])
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--filter-diagnostic",action="store_true")
    for flag in ("reviewed", "revised", "ablation"):
        p.add_argument("--" + flag, type=Path)
    args = p.parse_args()
    if not __debug__:
        p.error("Python assertions required")
    for k, arg in vars(args).items():
        if isinstance(arg, Path):
            setattr(args, k, arg.resolve())
    if args.action == "prepare":
        prepare(args)
    elif args.action == "measure":
        measure(args)
    else:
        check(summarize(read(args.out / "plan.json"), read(args.out / "observations.json"))
              == read(args.out / "ratios.json"), "result differs")
