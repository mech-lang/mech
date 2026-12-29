"""One warm-up and one measured prepared call per process in balanced blocks."""
from collections import defaultdict
from hashlib import sha256
import json
import math
from pathlib import Path
import random
from statistics import median
import subprocess

from qualify_mech import ROOT, ENV, digest, load, save

BLOCKS = 48
SEED = 11_692_717
NAMES = ["spmv","fft","md","viterbi","nw","bfs","merge"]

def paired_ratio(pairs):
    numerators = [m for m,c in pairs]
    denominators = [c for m,c in pairs]
    ratio = median(numerators) / median(denominators)
    rng = random.Random(SEED+1)
    draws = []
    for _ in range(10_000):
        indices = rng.choices(range(len(pairs)), k=len(pairs))
        draws.append(median(numerators[i] for i in indices) /
                     median(denominators[i] for i in indices))
    draws.sort()
    return ratio, [draws[250],draws[9749]]

def run(command, case):
    result = subprocess.run(command,cwd=case,env=ENV,text=True,capture_output=True,timeout=180)
    if result.returncode:
        raise RuntimeError((str(case),command,result.returncode,result.stderr[-1600:],result.stdout[-180:]))
    return result.stdout

def sample(case, info, actor, expected):
    if actor=="C":
        stdout = run(["./c-entry","sample",*info["arguments"]],case)
        result = json.loads(stdout)
        assert result["values"] == expected
        time = float(result["elapsed_ns"])
    else:
        stdout = run(["./mech-entry","sample"],case)
        fields = stdout.splitlines()
        sample_lines = [line.split()[1] for line in fields if line.startswith("sample ")]
        [sample_s] = sample_lines
        time = float(sample_s)*1e9
        statuses = [line for line in fields if line.startswith("call ")]
        assert statuses == ["call warm 0 0","call actual 0 0"]
        values = [line.split()[1] for line in fields if line.startswith("word ")]
        assert len(values)==2*len(expected)
        actual = sha256(bytes.fromhex("".join(values[len(expected):]))).hexdigest()
        first = sha256(bytes.fromhex("".join(values[:len(expected)]))).hexdigest()
        assert actual==first==info["output_sha256"]
    assert time>0 and math.isfinite(time)
    return time

def measure():
    mech = load(ROOT/"mech-qualification.json")
    control = load(ROOT/"c-qualification.json")
    assert set(mech)==set(control)==set(NAMES)
    actors = {}
    for name in NAMES:
        case=ROOT/"cases"/name
        assert control[name]["status"]=="C qualified"
        info=dict(control[name], c_sha256=digest(case/"c-entry"), **{"mech":mech[name]})
        if mech[name]["status"]=="qualified":
            assert mech[name]["binary_sha256"]==digest(case/"mech-entry")
            info["output_sha256"]=mech[name]["output_sha256"]
        actors[name]=info

    rng = random.Random(SEED)
    orders={}
    for name in NAMES:
        order = ["CM","MC"]*(BLOCKS//2) if "output_sha256" in actors[name] else ["C"]*BLOCKS
        rng.shuffle(order)
        orders[name]=order
    schedule=[]
    for block in range(BLOCKS):
        cases=NAMES.copy()
        rng.shuffle(cases)
        schedule.append([(name,orders[name][block]) for name in cases])
    plan=dict(scope=NAMES,blocks=BLOCKS,seed=SEED,schedule=schedule,
              host=json.loads(subprocess.check_output(["system_profiler","SPHardwareDataType","-json"],text=True))["SPHardwareDataType"][0]["chip_type"],
              clang=subprocess.check_output(["/opt/homebrew/opt/llvm/bin/clang","--version"],text=True).splitlines()[0],
              compiler_commit="38373ecb6ea23a8856168c5e5904cca962b362b3",
              boundary="Prepared compiled entry, with one untimed warm-up and a cache wash before each timed call",
              actors=actors)
    with (ROOT/"timing-plan.json").open("x") as target:
        json.dump(plan,target,indent=2)
    samples = defaultdict(list)
    fixtures={name:load(ROOT/"cases"/name/"typed-fixture.json")["expected"] for name in NAMES}
    with (ROOT/"observations.jsonl").open("x") as log:
        for block,rows in enumerate(schedule):
            for name, order in rows:
                info = actors[name]
                times = {actor:sample(ROOT/"cases"/name,info,actor,fixtures[name]) for actor in order}
                print(json.dumps(dict(block=block,case=name,order=order,duration_ns=times)),file=log,flush=True)
                samples[name].append(times)
            if (block+1)%12==0:
                print(f"{block+1}/{BLOCKS} timing blocks with live-out checks",flush=True)
    result={}
    for name, rows in samples.items():
        summary = dict(mech[name], c_median_ns=median(row["C"] for row in rows), ratio=None)
        if "M" in rows[0]:
            ratio, interval=paired_ratio([(row["M"],row["C"]) for row in rows])
            summary.update(mech_median_ns=median(row["M"] for row in rows),
                           ratio=ratio, ci95=interval)
        result[name]=summary
    save(ROOT/"results.json",dict(compiler_commit=plan["compiler_commit"],machine=plan["host"],
                                   clang=plan["clang"],cases=result,boundary=plan["boundary"],
                                   blocks=BLOCKS,plan_sha256=digest(ROOT/"timing-plan.json"),
                                   observations_sha256=digest(ROOT/"observations.jsonl")))
    for name in NAMES:
        print(name,result[name]["ratio"],result[name]["status"],flush=True)

if __name__=="__main__":
    measure()
