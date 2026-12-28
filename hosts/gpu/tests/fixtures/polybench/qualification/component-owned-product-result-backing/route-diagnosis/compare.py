"""Compare the two entry routes in one executable and bind both controls to the published run."""
from itertools import permutations
import hashlib
import json
import math
from pathlib import Path
import random
import runpy
import statistics
import subprocess
import sys

here=Path(__file__).resolve().parent
scratch=here.parent
repo=Path("/Users/cim310/.codex/worktrees/polybench-pr1000/mech")
qualified=scratch/"separate-shared-product-column-entry/full/entry/2mm/original"
plan=json.loads((scratch/"separate-shared-product-column-entry-suite/assembled/plan.json").read_bytes())
const=json.loads((repo/"hosts/gpu/tests/fixtures/polybench/cases.json").read_bytes())
values=next(row["expected"] for row in const["cases"] if row["name"]=="2mm")
validate=runpy.run_path(str(repo/"scripts/qualify-polybench-compact-call.py"))["validation"]
old=plan["actors"]["entry"]["2mm"]
argv={
 "published":old["B"]["argv"],
 "prepared":[str(here/"diagnostic"),"prepared","sample"],
 "direct":[str(here/"diagnostic"),"raw","sample"],
 "strict-c":old["C"]["argv"],
}

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def write(path,value):
    path.write_text(json.dumps(value,indent=2,allow_nan=False)+"\n")

refs={key:digest(args[0]) for key,args in argv.items()}
assert refs["published"]==old["B"]["sha256"] and refs["strict-c"]==old["C"]["sha256"]
assert refs["prepared"]==refs["direct"]
assert digest(here/"entry.o")==digest(qualified/"entry.o")
layout=subprocess.check_output(["nm","-n",here/"diagnostic"],text=True)
math_address=next(row for row in layout.splitlines() if row.endswith(" _mech_compact_f64_products"))
rng=random.Random(3284381)
orders=list(permutations(argv))
schedule=[list(order) for _ in range(2) for order in rng.sample(orders,len(orders))]
diagnosis={"argv":argv,"executables":refs,"object":digest(here/"entry.o"),
           "arithmetic":math_address,"schedule":schedule}
write(here/"plan.json",diagnosis)

samples={key:[] for key in argv}
with (here/"observations.jsonl").open("x") as log:
    for block,order in enumerate(schedule):
        for key in order:
            measured=subprocess.check_output(argv[key])
            if key=="strict-c":
                response=json.loads(measured.splitlines()[-1])
                assert len(response["values"])==len(values)
                assert all(math.isclose(x,y,rel_tol=1e-10,abs_tol=1e-9)
                           for x,y in zip(response["values"],values))
                seconds,=response["samples_seconds"]
            else:
                response=validate(measured.decode(),len(values),True)["actual"]
                assert response["liveout_sha256"]==old["B"]["expected"]["liveout_sha256"]
                seconds=response["seconds"]
            assert len(samples[key])==block and math.isfinite(seconds) and seconds>0
            samples[key].append(seconds)
            row={"block":block,"actor":key,"seconds":seconds,"stdout_sha256":hashlib.sha256(measured).hexdigest()}
            log.write(json.dumps(row)+"\n")
    log.flush()
for key in argv:
    assert digest(argv[key][0])==refs[key]
rng=random.Random(109123)
median=statistics.median
def compare(left,right):
    values={
        "ratio":median(samples[left])/median(samples[right]),
    }
    draws=[]
    for _ in range(10000):
        idx=[offset+rng.randrange(24) for offset in (0,24) for _ in range(24)]
        draws.append(median(samples[left][i] for i in idx)/median(samples[right][i] for i in idx))
    draws.sort()
    values["interval95"]=[draws[250],draws[9749]]
    return values
result={f"{left}/{right}":compare(left,right) for left,right in
        [("published","strict-c"),("prepared","strict-c"),("direct","strict-c"),
         ("published","prepared"),("prepared","direct")]}
write(here/"result.json",result)
print(json.dumps(result,indent=2))
