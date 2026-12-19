#!/usr/bin/env python3
"""A single predeclared campaign. Unchanged workers share a launch in every position."""
import argparse
import gzip
import hashlib
import json
import math
from pathlib import Path
import platform
import random
import runpy
from statistics import median, stdev, geometric_mean
import subprocess

here = Path(__file__).resolve().parent
public = runpy.run_path(str(here/"public.py"))
bench = runpy.run_path(str(here.parent/"benchmark-polybench-proofs.py"))
h = bench["h"]
check, digest, read, write = (h[k] for k in ("check","digest","read","write"))
SEED = 531004
BLOCKS = 24
DRAWS = 5000
LANES = ("entry","whole")


def actor(folder, receipt, lane):
    binary = folder/lane
    args = ["sample"] if lane=="entry" else ["whole","sample"]
    return ([binary,*args],receipt["worker_sha256"],receipt)


def c_worker(lane,index):
    pin = index["strict_kernel" if lane=="entry" else "control"]
    return ([Path(pin["path"]),"1" if lane=="entry" else "whole"],pin["sha256"],index["calls"]["actual"])


def jobs(args):
    all_cases = h["read"](h["ROOT"]/h["FIXTURE"]/"cases.json")["cases"]
    controls = read(args.controls/"index.json")["cases"]
    public_receipts = read(args.public/"public.json")
    small = read(args.small/"small.json")
    ablation = read(args.ablation/"ablation.json")
    for case in all_cases:
        name = case["name"]
        for lane in LANES:
            workers = {"C":c_worker(lane,controls[name])}
            refs, objects = {},{}
            for label, folder in (("before",args.before),("after",args.after)):
                forms = read(folder/name/"receipt.json")["enabled"]
                rec = forms["original"]
                check(forms["decoded"]["object"]==rec["object"], "decode mismatch")
                receipt = rec["calls"][lane]
                if label=="before":
                    expected = receipt
                check(receipt["liveout_sha256"]==expected["liveout_sha256"],name)
                pin = actor(folder/rec["worker"],receipt,lane)
                objects[label] = rec["object"]
                if label=="after" and objects["before"]==objects["after"]:
                    check(digest(pin[0][0].parent/"packets.rs")==digest(
                        workers["before"][0][0].parent/"packets.rs"), "changed packet")
                    # Both were linked and checked. Select one identical source,
                    # object and packet even if the linker assigned a fresh UUID.
                    refs[label] = "before"
                else:
                    refs[label] = label
                    workers[label] = pin
            if name in ablation:
                off = ablation[name]["off"]
                if "failure" not in off:
                    objects["disabled"] = off["object"]
                    if "alias" in off:
                        refs["disabled"] = refs[off["alias"]]
                    else:
                        refs["disabled"] = "disabled"
                        workers["disabled"] = actor(args.ablation/name/"off/original",off["calls"][lane],lane)
            cli = public_receipts[name]
            if "failure" not in cli:
                check(cli["object"] == objects["after"] and cli[lane] == expected["liveout_sha256"],name)
                folder = args.public/name
                check(digest(folder/"values.txt")==cli["input"],"changed CLI values")
                workers["cli"] = ([folder/"app"],cli["executable"],expected)
                refs["cli"] = "cli"
            yield "mini",name,lane,case,workers,refs,objects
        record = small[name]
        if "error" in record:
            continue
        folder = args.small/name
        check(digest(folder/"case.json")==record["payload"],"changed small fixture")
        small_case = read(folder/"case.json")
        for lane in LANES:
            commands = {"C":([folder/lane, "1" if lane=="entry" else "whole"],record[lane],record["calls"]),
                        "after":actor(folder/"original",record["workers"][lane],lane)}
            yield "small",name,lane,small_case,commands,{"after":"after"},{"after":record["original"]}


def measure(args):
    args.out.mkdir(parents=True,exist_ok=False)
    jobs_by_key, records = {},{}
    for suite,name,lane,case,workers,refs,objects in jobs(args):
        pins = {}
        for role,(cmd,sha,receipt) in workers.items():
            check(digest(cmd[0])==sha,(name,role,"wrong executable"))
            pins[role] = sha
        record = dict(hashes=pins,objects=objects,refs=refs,orders=[],observations=[])
        records.setdefault(suite,{}).setdefault(name,{})[lane] = record
        jobs_by_key[suite,name,lane] = case,workers,record
    check(len(records["mini"])==30,"MINI incomplete")
    plan = dict(seed=SEED,blocks=BLOCKS,draws=DRAWS,revision=args.revision,
                before="5b31bb0ce51c36892e38dbf03c79c93cc2ead5e1",
                machine=platform.machine(),system=platform.mac_ver()[0],
                clang=subprocess.check_output(["clang","--version"],text=True).splitlines()[0],
                small_flags=runpy.run_path(str(here/"sizes.py"))["flags"],
                flags=h["read"](h["ROOT"]/h["FIXTURE"]/"cases.json")["c_flags"])
    write(args.out/"plan.json",plan)
    rng = random.Random(SEED)
    for block in range(BLOCKS):
        keys = list(jobs_by_key)
        rng.shuffle(keys)
        for key in keys:
            suite,name,lane = key
            case,workers,record = jobs_by_key[key]
            order = list(workers)
            rng.shuffle(order)
            # Each worker occupies each launch position exactly once per block.
            rotations = [order[i:]+order[:i] for i in range(len(order))]
            rng.shuffle(rotations)
            samples = {k:[] for k in order}
            for rotation in rotations:
                for role in rotation:
                    pin = workers[role]
                    if role=="cli":
                        actual,sec = public["execute"](pin[0][0].parent,lane,case,pin[2]["shapes"])
                        check(actual==pin[2]["liveout_sha256"],"CLI changed output")
                    else:
                        sec = bench["sample"](role,lane,pin,case["expected"])
                    samples[role].append(sec)
            record["observations"].append(samples)
            record["orders"].append(rotations)
        write(args.out/"observations.json",records)
        print(f"retained block {block+1}/{BLOCKS}",flush=True)
    for _,workers,_ in jobs_by_key.values():
        for cmd,sha,_ in workers.values():
            check(digest(cmd[0])==sha,"changed executable")
    return records


def analyze(records):
    """Matched percentile intervals and max standardized log-ratio bands."""
    rng = random.Random(SEED+1)
    draws = [rng.choices(range(BLOCKS),k=BLOCKS) for _ in range(DRAWS)]
    result = {}
    for suite,cases in records.items():
        bands = []
        stats = {}
        for name,lanes in cases.items():
            check(set(lanes)==set(LANES),name)
            for lane,rec in lanes.items():
                obs = rec["observations"]
                check(len(obs)==len(rec["orders"])==BLOCKS,name)
                for block,orders in zip(obs,rec["orders"]):
                    check(block.keys()==rec["hashes"].keys() and len(orders)==len(block),name)
                    for row in orders+list(zip(*orders,strict=True)):
                        check(sorted(row)==sorted(block), "unbalanced launches")
                    for vals in block.values():
                        check(len(vals)==len(block) and all(0 < x < math.inf for x in vals),name)
                def ratios(indices):
                    times = {k:median(x for i in indices for x in obs[i][k]) for k in obs[0]}
                    r = {k:times[actor]/times["C"] for k,actor in rec["refs"].items()}
                    if "before" in r:
                        r["gain_pct"] = 100*(r["before"]/r["after"]-1)
                    if "disabled" in r:
                        r["enabled_gain_pct"] = 100*(r["disabled"]/r["after"]-1)
                    if "cli" in r:
                        r["cli_vs_worker"] = r["cli"]/r["after"]
                    return r
                point = ratios(range(BLOCKS))
                sampled = [ratios(d) for d in draws]
                row = stats.setdefault(name,{}).setdefault(lane,{})
                for key,value in point.items():
                    dist = sorted(d[key] for d in sampled)
                    row[key] = [value,dist[124],dist[4875]]
                center = math.log(point["after"])
                diffs = [math.log(d["after"])-center for d in sampled]
                se = stdev(diffs)
                bands.append((row,center,diffs,se))
        # One family includes both boundaries. A max statistic over the
        # common block draw preserves covariation between programs.
        maxima = sorted(max((abs(d[i])/s if s else 0.0) for _,_,d,s in bands)
                        for i in range(DRAWS))
        critical = maxima[4749]
        for row,center,_,se in bands:
            row["simultaneous"] = [math.exp(center-critical*se),math.exp(center+critical*se)] if se else None
        summary = {}
        for lane in LANES:
            rows = [r[lane] for r in stats.values()]
            summary[lane] = {}
            for arm in ("before","after","cli"):
                selected = [r[arm] for r in rows if arm in r]
                if selected:
                    summary[lane][arm] = dict(n=len(selected),ratio=geometric_mean(r[0] for r in selected),
                        wins=sum(r[2]<1 for r in selected),losses=sum(r[1]>1 for r in selected))
            summary[lane]["simultaneous_wins"] = sum(r["simultaneous"] is not None and r["simultaneous"][1]<1 for r in rows)
        result[suite] = dict(summary=summary,cases=stats,critical=critical)
        print(suite,summary,flush=True)
    return result


if __name__=="__main__":
    p = argparse.ArgumentParser()
    p.add_argument("action",choices=["measure","verify"])
    for k in ("out","before","after","controls","public","small","ablation","archive"):
        p.add_argument("--"+k,type=Path)
    p.add_argument("--revision")
    args = p.parse_args()
    if args.action=="measure":
        records = measure(args)
        write(args.out/"statistics.json",analyze(records))
    else:
        payload = json.loads(gzip.decompress(args.archive.read_bytes())) if args.archive else {
            k:read(args.out/(k+".json")) for k in ("observations","statistics","plan")}
        check((payload["plan"]["seed"],payload["plan"]["blocks"],payload["plan"]["draws"])==
              (SEED,BLOCKS,DRAWS),"wrong protocol")
        check(analyze(payload["observations"])==payload["statistics"],"reported results differ")
