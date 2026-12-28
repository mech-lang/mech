"""Compare the selected released workers, the rebound control, and the inline candidate."""
from itertools import permutations
from random import Random
from statistics import median
import math
import os
import runpy
from common import *

out = HERE / "release-crossover"
out.mkdir()
selected = read(RELEASE)
register_control = read(SCRATCH/"inline-f64-result-pair-lifecycle-register-only/baseline-qualified/arm/arm.json")
plan = read(HERE/"studies"/HERE.name/"plan.json")
validate = runpy.run_path(str(TOOLS/"qualify-polybench-compact-call.py"))["validation"]
expected = {case["name"]:case["expected"] for case in read(FIXTURE/"cases.json")["cases"]}
environment = {key:value for key,value in os.environ.items() if not key.startswith(("MECH_","DYLD_","LD_"))}
result = {}
for lane in ("whole","entry"):
    checks=result[lane]={}
    for case in ("mvt","bicg"):
        actors=dict(plan["actors"][lane][case])
        if lane=="whole":
            released=selected["boundary_workers"]["cases"][case]["original"]["whole"]
            control=register_control["boundary_workers"]["cases"][case]["original"]["whole"]
        else:
            worker=selected["inventory"]["cases"][case]["original"]["worker"]
            released={"argv":[worker["path"],"sample"],"sha256":worker["sha256"]}
            worker=register_control["inventory"]["cases"][case]["original"]["worker"]
            control={"argv":[worker["path"],"sample"],"sha256":worker["sha256"]}
        assert actors["A"]["sha256"] == released["sha256"]
        actors["R"]=released
        actors["A"]=control
        for actor in actors.values():
            assert sha(Path(actor["argv"][0]))==actor["sha256"]
        schedules=[]
        variants=list(permutations("RABC"))
        rng=Random(case+" "+lane+" release, register-only preview and terminal runtime")
        for _ in range(4):
            rng.shuffle(variants)
            schedules.extend(variants)
        write(out/(lane+"-"+case+"-plan.json"),
              {"orders":schedules,"workers":{k:v["sha256"] for k,v in actors.items()}})
        blocks=[]
        for order in schedules:
            values={}
            for role in order:
                found=subprocess.run(actors[role]["argv"],cwd=REPO,env=environment,
                                     capture_output=True,text=True,check=True).stdout
                if role=="C" and lane=="entry":
                    report=json.loads(found.splitlines()[-1])
                    assert len(report["values"])==len(expected[case])
                    assert all(math.isclose(a,b,rel_tol=1e-10,abs_tol=1e-9)
                               for a,b in zip(report["values"],expected[case]))
                    seconds,=report["samples_seconds"]
                else:
                    sample=validate(found,len(expected[case]),True)["actual"]
                    seconds=sample["seconds"]
                    if role!="C":
                        assert sample["liveout_sha256"]==actors["B"]["expected"]["liveout_sha256"]
                assert math.isfinite(seconds) and seconds>0
                values[role]=seconds
            blocks.append(values)
        def ratio(rows,a,b):
            return median(r[a] for r in rows)/median(r[b] for r in rows)
        estimates = {}
        for a,b in (("R","A"),("A","B"),("R","B")):
            rng = Random(case+lane+a+b)
            draws = sorted(100*(ratio([blocks[rng.randrange(len(blocks))] for row in blocks],a,b)-1)
                           for _ in range(12000))
            estimates[a+"-"+b]={"previous_ratio":ratio(blocks,a,"C"), "new_ratio":ratio(blocks,b,"C"),
                                "speedup_percent":100*(ratio(blocks,a,b)-1),
                                "ci95_percent":[draws[299],draws[11699]]}
        checks[case]=estimates
        write(out/(lane+"-"+case+".json"),{"observations":blocks,"comparisons":estimates})
        print(lane,case,estimates,flush=True)
write(out/"comparison.json",result)
