"""Time the two qualified compact programs against strict Clang."""
from collections import defaultdict
from hashlib import sha256
from pathlib import Path
import json
import math
import random
import subprocess
import sys

from qualify_math_benchmarks import ROOT,PRIOR,NAMES,EXAMPLE
from qualify_mech import digest,load,save
sys.path.insert(0,str(PRIOR))
from measure import BLOCKS,SEED,run,paired_ratio
from prepare_c import CLANG,C_FLAGS

LANES=("entry","whole")

def sample(name,lane,role,config,expected):
    case=ROOT/"qualification"/name
    if role=="C":
        c=config["C"]
        output=run(["./c-worker",lane,*c["arguments"]],Path(c["directory"]))
        warm,actual=map(json.loads,output.splitlines())
        assert warm["elapsed_ns"]==0 and warm["values"]==expected and actual["values"]==expected
        duration=float(actual["elapsed_ns"])
    else:
        actor=case/"original"
        output=run(["./mech-"+lane,"sample"],actor)
        fields=output.splitlines()
        assert [l for l in fields if l.startswith("call ")]==["call warm 0 0","call actual 0 0"]
        words=[l.split()[1] for l in fields if l.startswith("word ")]
        count=len(expected)
        assert len(words)==2*count
        identity=config["original"]["qualified"][lane]["output_sha256"]
        assert sha256(bytes.fromhex("".join(words[:count]))).hexdigest()==identity
        assert sha256(bytes.fromhex("".join(words[count:]))).hexdigest()==identity
        [seconds]=[l.split()[1] for l in fields if l.startswith("sample ")]
        duration=float(seconds)*1e9
    assert duration>0 and math.isfinite(duration)
    return duration

def measure():
    qualified=load(ROOT/"qualification.json")
    assert set(qualified)==set(NAMES)
    for name,actor in qualified.items():
        c=actor["C"]
        assert digest(Path(c["directory"])/"c-worker")==c["binary_sha256"]
        d=ROOT/"qualification"/name/"original"
        assert digest(d/"entry.o")==actor["original"]["object_sha256"]
        for lane in LANES:
            assert digest(d/("mech-"+lane))==actor["original"]["qualified"][lane]["binary_sha256"]
            assert actor["original"]["qualified"][lane]["max_error"]<=1e-9
    rng=random.Random(SEED+1001)
    orders={}
    for name in NAMES:
        for lane in LANES:
            options=["MC","CM"]*(BLOCKS//2)
            rng.shuffle(options)
            orders[lane,name]=options
    schedule=[]
    groups=list(orders)
    for block in range(BLOCKS):
        order=groups.copy()
        rng.shuffle(order)
        schedule.append([(lane,key,orders[lane,key][block]) for lane,key in order])
    out=ROOT/"measurement"
    out.mkdir()
    plan=dict(base=(ROOT/"base.git").read_text().strip(),driver_sha256=digest(EXAMPLE),
        implementation_patch_sha256=digest(ROOT/"fix.patch"),
        clang=subprocess.check_output([CLANG,"--version"],text=True).splitlines()[0],
        clang_options=C_FLAGS,
        host=json.loads(subprocess.check_output(["system_profiler","SPHardwareDataType","-json"],text=True))["SPHardwareDataType"][0]["chip_type"],
        boundary={"entry":"Prepared compiled entry", "whole":"Caller inputs ready through binding, execution and release"},
        blocks=BLOCKS,seed=SEED+1001,actors=qualified,schedule=schedule)
    save(out/"plan.json",plan)
    expected={name:load(ROOT/"qualification"/name/"typed-fixture.json")["expected"] for name in NAMES}
    data=defaultdict(list)
    with (out/"observations.jsonl").open("x") as log:
        for block,rows in enumerate(schedule):
            for lane,case,order in rows:
                times={actor:sample(case,lane,actor,qualified[case],expected[case]) for actor in order}
                data[lane,case].append((times["M"],times["C"]))
                print(json.dumps(dict(block=block,boundary=lane,case=case,order=order,duration_ns=times)),file=log,flush=True)
            if (block+1)%12==0:
                print(f"{block+1}/{BLOCKS} matched blocks validated",flush=True)
    scores={}
    for name in NAMES:
        scores[name]={}
        for lane in LANES:
            ratio,interval=paired_ratio(data[lane,name])
            scores[name][lane]={"mech_over_clang":ratio,"paired_ci95":interval}
        print(name,scores[name],flush=True)
    save(out/"results.json",dict(scores=scores,host=plan["host"],clang=plan["clang"],
        blocks=BLOCKS,driver_sha256=plan["driver_sha256"],base=plan["base"],
        implementation_patch_sha256=plan["implementation_patch_sha256"],
        plan_sha256=digest(out/"plan.json"),observations_sha256=digest(out/"observations.jsonl")))

if __name__=="__main__":
    measure()
