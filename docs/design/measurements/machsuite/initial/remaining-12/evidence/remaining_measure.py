"""Interleave the two Mech revisions and strict C at both boundaries."""
from collections import defaultdict
from hashlib import sha256
from itertools import permutations
from pathlib import Path
import json
import math
import random
import subprocess
import sys

from remaining_c import CASES, ROOT, PRIOR, CLANG
from remaining_native import PINS
sys.path.insert(0,str(PRIOR))
from measure import BLOCKS,SEED,run
from qualify_mech import digest,load,save

LANES=("entry","whole")
ACTORS=("A","B","C")

def check_plan():
    c=load(ROOT/"c-qualification.json")
    mech=load(ROOT/"qualification.json")
    assert set(CASES)==set(c)==set(mech)
    selected={}
    excluded={}
    for name,record in mech.items():
        source=ROOT/"cases"/name
        for role,actor in record.items():
            assert actor["source_sha256"]==digest(source/"main.mec")
            assert actor["inputs_sha256"]==digest(source/"typed-inputs.json")
            assert actor["compiler_commit"]==PINS[role]["commit"]
        if c[name]["status"]!="C qualified" or any(actor["status"]!="qualified" for actor in record.values()):
            excluded[name]={"C":c[name],**record}
            continue
        assert c[name]["sanitizers"]=="passed"
        assert c[name]["binary_sha256"]==digest(source/"c-worker")
        for role,actor in record.items():
            assert actor["object_sha256"]==digest(source/role/"entry.o")
            for lane,info in actor["qualified"].items():
                assert info["binary_sha256"]==digest(source/role/("mech-"+lane))
        selected[name]={"C":c[name],**record}
    return selected,excluded

def sample(name,lane,role,infos,expected):
    base=ROOT/"cases"/name
    if role=="C":
        result=run(["./c-worker",lane,*infos["C"]["arguments"]],base)
        warm,actual=(json.loads(line) for line in result.splitlines())
        assert warm["elapsed_ns"]==0 and warm["values"]==expected and actual["values"]==expected
        ns=float(actual["elapsed_ns"])
    else:
        result=run(["./mech-"+lane,"sample"],base/role)
        fields=result.splitlines()
        assert [l for l in fields if l.startswith("call ")]==["call warm 0 0","call actual 0 0"]
        cells=[line.split()[1] for line in fields if line.startswith("word ")]
        count=len(expected)
        assert len(cells)==2*count
        identity=infos[role]["qualified"][lane]["output_sha256"]
        assert sha256(bytes.fromhex("".join(cells[:count]))).hexdigest()==identity
        assert sha256(bytes.fromhex("".join(cells[count:]))).hexdigest()==identity
        value,=[line.split()[1] for line in fields if line.startswith("sample ")]
        ns=float(value)*1e9
    assert math.isfinite(ns) and ns>0
    return ns

def measure():
    selected,excluded=check_plan()
    scope=list(selected)
    assert len(scope)>0
    out=ROOT/"measurement"
    out.mkdir()
    collected=out/"observations.jsonl"
    rng=random.Random(SEED+294)
    orders={}
    for lane in LANES:
        for name in scope:
            options=list(map("".join,permutations(ACTORS)))
            assert BLOCKS%len(options)==0
            dispatch=options*(BLOCKS//len(options))
            rng.shuffle(dispatch)
            orders[lane,name]=dispatch
    groups=list(orders)
    schedule=[]
    for block in range(BLOCKS):
        calls=groups.copy()
        rng.shuffle(calls)
        schedule.append([(lane,name,orders[lane,name][block]) for lane,name in calls])
    settings=dict(
        checkpoints={role:value["commit"] for role,value in PINS.items()},
        machine=json.loads(subprocess.check_output(["system_profiler","SPHardwareDataType","-json"],text=True))["SPHardwareDataType"][0]["chip_type"],
        clang=subprocess.check_output([CLANG,"--version"],text=True).splitlines()[0],
        upstream=load(ROOT/"upstream-blobs.json")["ref"],blocks=BLOCKS,scope=scope,
        actors=selected,excluded=excluded,schedule=schedule,seed=SEED+294,
        boundaries={
            "entry":"Prepared inputs, result slots, and context. Every operation inside the entry is charged.",
            "whole":"Caller inputs ready. Charge binding, call-owned storage, execution and reclamation. Both clocks pause for validation.",
        },
    )
    save(out/"plan.json",settings)
    fixtures={n:load(ROOT/"cases"/n/"typed-fixture.json")["expected"] for n in scope}
    data=defaultdict(list)
    with collected.open("x") as fp:
        for block,rows in enumerate(schedule):
            for lane,name,order in rows:
                times={role:sample(name,lane,role,selected[name],fixtures[name]) for role in order}
                data[lane,name].append(times)
                print(json.dumps(dict(block=block,boundary=lane,case=name,order=order,duration_ns=times)),file=fp,flush=True)
            if (block+1)%12==0:
                print(f"{block+1}/{BLOCKS} blocks, every measured output validated",flush=True)
    result=summarize(data,scope)
    save(out/"results.json",dict(checkpoints=settings["checkpoints"],machine=settings["machine"],clang=settings["clang"],
        upstream=settings["upstream"],blocks=BLOCKS,scope=scope,excluded=excluded,measures=result,
        plan_sha256=digest(out/"plan.json"),observations_sha256=digest(collected)))
    for lane in LANES:
        print(lane,result[lane]["geometric_mean"],flush=True)

from statistics import mean,median
from measure import paired_ratio

def geometric(values):
    return math.exp(mean(math.log(v) for v in values))

def summarize(data,scope):
    output={}
    rng=random.Random(SEED+823)
    draws=[rng.choices(range(BLOCKS),k=BLOCKS) for _ in range(10_000)]
    for lane in LANES:
        cases={}
        times={}
        for name in scope:
            rows=data[lane,name]
            assert len(rows)==BLOCKS
            a,ac=paired_ratio([(r["A"],r["C"]) for r in rows])
            b,bc=paired_ratio([(r["B"],r["C"]) for r in rows])
            ratio,rc=paired_ratio([(r["A"],r["B"]) for r in rows])
            times[name]={role:[r[role] for r in rows] for role in ACTORS}
            cases[name]=dict(before_mech_c=a,before_mech_c_ci95=ac,
                             after_mech_c=b,after_mech_c_ci95=bc,
                             speedup=ratio,speedup_ci95=rc,speedup_percent=100*(ratio-1))
        aggregate={}
        for metric,num,den in [("before_mech_c","A","C"),("after_mech_c","B","C"),("speedup","A","B")]:
            estimates = sorted(geometric(
                median(times[name][num][k] for k in draw) /
                median(times[name][den][k] for k in draw)
                for name in scope
            ) for draw in draws)
            aggregate[metric]=geometric(row[metric] for row in cases.values())
            aggregate[metric+"_ci95"]=[estimates[250],estimates[9749]]
        aggregate["speedup_percent"]=100*(aggregate["speedup"]-1)
        output[lane]=dict(cases=cases,geometric_mean=aggregate)
    return output

if __name__=="__main__":
    measure()
