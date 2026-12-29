"""Balanced, correctness-checked timing blocks for one frozen size matrix."""
from collections import defaultdict
from itertools import permutations
from pathlib import Path
import argparse
import json
import math
import os
import random

from qualify_sizes import ROOT, PINNED_BASE, CASES, SIZES, c, digest, json_read, json_write
from measure import BLOCKS, SEED, paired_ratio, run

LANES = ("entry","whole")
BASE = "bd582a0506c3801f949582cf07b49fb54d36822b"

def case_actors(name, lane, baseline, candidate):
    path = ROOT / "cases" / name
    q = json_read(path/"qualification.json")
    selected = {}
    for role, base in [("A",baseline/name if baseline else path), ("B",candidate/name if candidate else None)]:
        if base is None:
            continue
        proof = json_read(base/"qualification.json")["original"]
        where = base/"original"
        bin_name = "mech-"+lane
        assert proof["object_sha256"] == digest(where/"entry.o")
        assert proof["qualified"][lane]["binary_sha256"] == digest(where/bin_name)
        assert proof["qualified"][lane]["output_sha256"] == q["original"]["qualified"][lane]["output_sha256"]
        selected[role] = dict(path=str(where), binary=bin_name, info=proof["qualified"][lane])
    reference = q["C"]
    assert reference["binary_sha256"]==digest(path/"c-worker")
    assert reference["input_data_sha256"]==digest(path/"input.data")
    selected["C"] = dict(path=str(path), binary="c-worker", info=reference)
    return selected

def sample(actor, role, lane, expected):
    path = Path(actor["path"])
    info = actor["info"]
    if role == "C":
        raw = run(["./"+actor["binary"],lane,*info["arguments"]],path)
        warm, result = map(json.loads, raw.splitlines())
        assert warm["elapsed_ns"] == 0 and result["values"] == warm["values"] == expected
        ns = float(result["elapsed_ns"])
    else:
        raw = run(["./"+actor["binary"],"sample"],path).splitlines()
        assert [line for line in raw if line.startswith("call ")] == ["call warm 0 0","call actual 0 0"]
        words = [line.split()[1] for line in raw if line.startswith("word ")]
        n = len(expected)
        assert len(words) == 2*n
        from hashlib import sha256
        assert all(sha256(bytes.fromhex("".join(group))).hexdigest()==info["output_sha256"]
                   for group in (words[:n], words[n:]))
        value, = [line.split()[1] for line in raw if line.startswith("sample ")]
        ns = float(value)*1e9
    assert ns > 0 and math.isfinite(ns)
    return ns

def aggregate(data,names,lane,num,den):
    return math.exp(sum(math.log(paired_ratio([(r[num],r[den]) for r in data[lane,name]])[0])
                        for name in names)/len(names))

def summarize(rows,names,compared):
    ratios = [("baseline","A","C")]
    if compared:
        ratios += [("candidate","B","C"),("speedup","A","B")]
    output = {}
    for lane in LANES:
        cases = {}
        for name in names:
            cases[name] = {
                label: {"ratio":value,"ci95":bound} for label,num,den in ratios
                for value,bound in [paired_ratio([(r[num],r[den]) for r in rows[lane,name]])]
            }
        per_size = {}
        for size in SIZES:
            cells = [n for n in names if n.endswith("/"+size)]
            if cells:
                per_size[size] = {
                    label:math.exp(sum(math.log(cases[n][label]["ratio"]) for n in cells)/len(cells))
                    for label,_,_ in ratios
                }
        output[lane] = dict(cases=cases,geometric_mean_by_size=per_size)
    return output

def measure(args):
    scope = args.cases or [f"{n}/{s}" for s in SIZES for n in CASES]
    assert len(scope)==len(set(scope))
    qualification = json_read(ROOT/"qualification.json")
    for name in scope:
        assert "failure" not in qualification[name]
    baseline = args.baseline.resolve() if args.baseline else None
    assert (baseline is not None) == (args.baseline_commit is not None) == (args.baseline_driver is not None)
    baseline_commit = args.baseline_commit or BASE
    baseline_driver = args.baseline_driver or PINNED_BASE
    candidate = args.candidate.resolve() if args.candidate else None
    assert (args.candidate_commit is not None) == (candidate is not None)
    pairings = [(lane,name) for lane in LANES for name in scope]
    expected = {name:json_read(ROOT/"cases"/name/"typed-fixture.json")["expected"] for name in scope}
    actors = {lane:{name:case_actors(name,lane,baseline,candidate) for name in scope} for lane in LANES}
    seed = SEED+502
    rng = random.Random(seed)
    roles = ("A","B","C") if candidate else ("A","C")
    schedules = {}
    for group in pairings:
        options = list(permutations(roles))
        assert BLOCKS % len(options) == 0
        order = options * (BLOCKS // len(options))
        rng.shuffle(order)
        schedules[group] = order
    schedule = []
    for index in range(BLOCKS):
        groups = pairings.copy()
        rng.shuffle(groups)
        schedule.append([(lane,name,schedules[lane,name][index]) for lane,name in groups])
    where = args.out.resolve()
    where.mkdir()
    json_write(where/"plan.json",{
        "baseline":baseline_commit,"baseline_driver_sha256":digest(baseline_driver),"candidate":args.candidate_commit,
        "scope":scope,"blocks":BLOCKS,"seed":seed,"actors":actors,"schedule":schedule,"clang_flags":c.C_FLAGS,
        "load_at_start":os.getloadavg(),
        "boundaries":{"entry":"Prepared input and result/workspace. Time native compiled entry.",
                      "whole":"Already formed caller inputs. Time binding, execution-owned storage, execution and reclamation."},
    })
    data=defaultdict(list)
    with (where/"observations.jsonl").open("x") as trace:
        for i, batch in enumerate(schedule):
            for lane,name,order in batch:
                times = {role:sample(actors[lane][name][role],role,lane,expected[name]) for role in order}
                data[lane,name].append(times)
                trace.write(json.dumps(dict(block=i,lane=lane,case=name,order=order,time_ns=times))+"\n")
            trace.flush()
            if (i+1)%8 == 0:
                print(f"{i+1}/{BLOCKS} blocks, all outputs checked",flush=True)
    output=summarize(data,scope,candidate is not None)
    json_write(where/"results.json",dict(baseline=baseline_commit,candidate=args.candidate_commit,
               plan_sha256=digest(where/"plan.json"),observation_sha256=digest(where/"observations.jsonl"),**output))
    for lane,result in output.items():
        print(lane, result["geometric_mean_by_size"],flush=True)

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out",type=Path,required=True)
    parser.add_argument("--case",action="append",dest="cases")
    parser.add_argument("--baseline",type=Path)
    parser.add_argument("--baseline-commit")
    parser.add_argument("--baseline-driver",type=Path)
    parser.add_argument("--candidate",type=Path)
    parser.add_argument("--candidate-commit")
    measure(parser.parse_args())
