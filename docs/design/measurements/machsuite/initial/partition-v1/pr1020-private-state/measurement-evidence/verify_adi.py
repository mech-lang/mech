"""Verify the one changed PolyBench case against the archived reference and workers."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from hashlib import sha256
from itertools import permutations
from random import Random
import json
import math
import runpy
import shutil
import subprocess
import sys

ROOT=Path(__file__).resolve().parent
REPO=Path("./mech")
ARCHIVE=Path("./scratch/polybench-inlined-placement")
CONTROL=ARCHIVE/"matched-inlined-placement/sweep-01/plan.json"
LABELS=("entry","whole")
SIDES=("A","B","C")
FORMS=("original","decoded")
N=48
SEED=11694360
validator=runpy.run_path(str(REPO/"scripts/qualify-polybench-compact-call.py"))
controls=json.loads(CONTROL.read_bytes())["actors"]
keys=("status","origin","shapes","cells","liveout_sha256","max_absolute_error")
expected_values=next(c["expected"] for c in json.loads((validator["FIXTURE"]/"cases.json").read_bytes())["cases"] if c["name"]=="adi")
sys.path.insert(0,"./scratch/holdout")
from measure import paired_ratio

def export_config(lane):
    base=ARCHIVE/("all-entry/adi" if lane=="entry" else "all-arm/whole/arm/adi")
    actors={form:{} for form in FORMS}
    for form in FORMS:
        original=base/form
        check=[] if lane=="entry" else ["whole","check"]
        sample=["sample"] if lane=="entry" else ["whole"]
        expected=controls[lane]["adi"]["C"]["expected"]
        changed=ROOT/"verify/polybench/adi"/form/"entry.o"
        for role,obj in [("A",original/"entry.o"),("B",changed)]:
            work=ROOT/"adi"/lane/role/form
            work.mkdir(parents=True)
            for filename in ["main.rs","packets.rs"]+(["automatic.rs"] if lane=="whole" else []):
                shutil.copy2(original/filename,work/filename)
            shutil.copy2(obj,work/"entry.o")
            shutil.copytree(REPO/"hosts/gpu/src/native_artifact/compact_runtime",work/"compact_runtime")
            if lane=="entry":
                command=["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort","-C","link-arg=entry.o","main.rs","-o","worker"]
                command=validator["compact_runtime_link"](command,work/"entry.o")
            else:
                command=json.loads((original/"qualification.json").read_bytes())["link"]
            subprocess.run(command,cwd=work,check=True,capture_output=True)
            checked=subprocess.check_output([work/"worker",*check],cwd=work,text=True)
            (work/"check.stdout").write_text(checked)
            for record in validator["validation"](checked,len(expected_values),False).values():
                assert {k:record[k] for k in keys}==expected
            actors[form][role]={"argv":[str(work/"worker"),*sample],"sha256":sha256((work/"worker").read_bytes()).hexdigest(),"expected":expected}
        print(lane,form,"outputs matched",flush=True)
    actors["original"]["C"]=controls[lane]["adi"]["C"]
    assert sha256(Path(actors["original"]["C"]["argv"][0]).read_bytes()).hexdigest()==actors["original"]["C"]["sha256"]
    return lane, actors

def read_sample(lane,role,actor):
    argv=actor["argv"]
    reply=subprocess.check_output(argv,cwd=Path(argv[0]).parent,text=True)
    if lane=="entry" and role=="C":
        result=json.loads(reply.splitlines()[-1])
        assert len(result["values"])==len(expected_values)
        assert all(math.isclose(x,y,rel_tol=1e-10,abs_tol=1e-9) for x,y in zip(result["values"],expected_values))
        duration,=result["samples_seconds"]
    else:
        calls=validator["validation"](reply,len(expected_values),True)
        assert all({k:record[k] for k in keys}==actor["expected"] for record in calls.values())
        duration=calls["actual"]["seconds"]
    return duration

def measure(actors):
    rng=Random(SEED)
    orders={lane:list(map("".join,permutations(SIDES)))*(N//6) for lane in LABELS}
    schedule=[]
    for order in orders.values():
        rng.shuffle(order)
    for block in range(N):
        group=list(LABELS)
        rng.shuffle(group)
        schedule.append([(lane,orders[lane][block]) for lane in group])
    save=ROOT/"adi"
    (save/"plan.json").write_text(json.dumps({"actors":actors,"schedule":schedule,"seed":SEED},indent=2)+"\n")
    rows={lane:[] for lane in LABELS}
    with (save/"observations.jsonl").open("x") as log:
        for index, schedule in enumerate(schedule):
            for lane,order in schedule:
                times={r:read_sample(lane,r,actors[lane]["original"][r]) for r in order}
                rows[lane].append(times)
                print(json.dumps(dict(block=index,lane=lane,order=order,seconds=times)),file=log,flush=True)
    result={}
    for lane, times in rows.items():
        result[lane]={label:paired_ratio([(r[upper],r[lower]) for r in times]) for label,upper,lower in
            [("before_mech_c","A","C"),("after_mech_c","B","C"),("speedup","A","B")]}
    (save/"results.json").write_text(json.dumps(result,indent=2)+"\n")
    print(result,flush=True)

if __name__=="__main__":
    with ThreadPoolExecutor(max_workers=2) as pool:
        a=dict(pool.map(export_config,LABELS))
    measure(a)
