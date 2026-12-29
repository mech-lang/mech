"""Pair the original PolyBench starting compiler with the final compiler and Clang."""
from collections import defaultdict
from itertools import permutations
import json
import math
from pathlib import Path
import random
from statistics import mean
import subprocess

from measure import BLOCKS, NAMES, SEED, paired_ratio, sample
from qualify_mech import ROOT, digest, load, save

BEFORE = "58c085a5e508b21766482d5c12c45009d53871f3"
AFTER = "38373ecb6ea23a8856168c5e5904cca962b362b3"
CONTROL = ROOT / "transfer/profiling-baseline"
STUDY = ROOT / "transfer/matched"

def main():
    status = load(CONTROL/"compile.json")
    final = load(ROOT/"mech-qualification.json")
    clang = load(ROOT/"c-qualification.json")
    prior_plan = load(ROOT/"timing-plan.json")
    assert set(status)==set(final)==set(clang)==set(NAMES)
    before = {}
    actors = {}
    fixtures = {}
    for name in NAMES:
        candidate = ROOT/"cases"/name
        original = CONTROL/name
        fixtures[name]=load(candidate/"typed-fixture.json")["expected"]
        assert final[name]["status"]=="qualified" and clang[name]["status"]=="C qualified"
        assert digest(candidate/"mech-entry")==final[name]["binary_sha256"]
        assert digest(candidate/"c-entry")==prior_plan["actors"][name]["c_sha256"]
        if status[name]["compact_object_emitted"]:
            before[name]=load(original/"qualification.json")
            qual=before[name]
            assert qual["pin"]==BEFORE and qual["liveout_sha256"]==final[name]["output_sha256"]
            assert qual["binary_sha256"]==digest(original/"mech-entry")
            assert qual["object_sha256"]==digest(original/"entry.o")
            assert digest(original/"main.rs")==digest(candidate/"main.rs")
            assert digest(original/"packets.rs")==digest(candidate/"packets.rs")
        actors[name]=dict(
            c_sha256=digest(candidate/"c-entry"),
            before_compilation=status[name],
            before=before.get(name),after=final[name],
            source_sha256=digest(candidate/"main.mec"),
            bindings_sha256=digest(candidate/"typed-inputs.json"),
            expected_outputs_sha256=digest(candidate/"typed-fixture.json"),
        )

    orders={}
    rng=random.Random(SEED+293)
    for name in NAMES:
        if name in before:
            all_orders=list(map("".join,permutations("BFC")))
            assert BLOCKS%len(all_orders)==0
            order=all_orders*(BLOCKS//len(all_orders))
        else:
            assert BLOCKS%2==0
            order=["FC","CF"]*(BLOCKS//2)
        rng.shuffle(order)
        orders[name]=order
    schedule=[]
    for index in range(BLOCKS):
        names=NAMES.copy()
        rng.shuffle(names)
        schedule.append([(name,orders[name][index]) for name in names])

    STUDY.mkdir()
    plan=dict(
        before_commit=BEFORE,after_commit=AFTER,blocks=BLOCKS,seed=SEED+293,
        hardware=json.loads(subprocess.check_output(["system_profiler","SPHardwareDataType","-json"],text=True))["SPHardwareDataType"][0]["chip_type"],
        clang=prior_plan["clang"],boundary=prior_plan["boundary"],
        before_driver_sha256=digest(CONTROL/"driver"),actors=actors,schedule=schedule,
    )
    path=STUDY/"plan.json"
    with path.open("x") as out:
        json.dump(plan,out,indent=2)
    observations=STUDY/"observations.jsonl"
    data=defaultdict(list)
    with observations.open("x") as out:
        for index, block in enumerate(schedule):
            for name,order in block:
                candidate=ROOT/"cases"/name
                original=CONTROL/name
                times={}
                for actor in order:
                    if actor=="C":
                        times[actor]=sample(candidate,clang[name],"C",fixtures[name])
                    elif actor=="F":
                        times[actor]=sample(candidate,final[name],"M",fixtures[name])
                    else:
                        times[actor]=sample(original,dict(output_sha256=before[name]["liveout_sha256"]),"M",fixtures[name])
                data[name].append(times)
                print(json.dumps(dict(block=index,case=name,order=order,duration_ns=times)),file=out,flush=True)
            if (index+1)%12==0:
                print(f"{index+1}/{BLOCKS} matched blocks, all live-outs validated",flush=True)
    results={}
    for name in NAMES:
        rows=data[name]
        final_ratio,final_ci=paired_ratio([(r["F"],r["C"]) for r in rows])
        entry=dict(
            after_mech_c=final_ratio,after_mech_c_ci95=final_ci,
            before_mech_c=None,before_mech_c_ci95=None,
            before_over_after=None,before_over_after_ci95=None,mech_speedup_percent=None,
            before_compiled=status[name]["compact_object_emitted"],before_detail=status[name]["detail"],
            after_compiled=True,
        )
        if name in before:
            original_ratio,original_ci=paired_ratio([(r["B"],r["C"]) for r in rows])
            change,change_ci=paired_ratio([(r["B"],r["F"]) for r in rows])
            entry.update(
                before_mech_c=original_ratio,before_mech_c_ci95=original_ci,
                before_over_after=change,before_over_after_ci95=change_ci,
                mech_speedup_percent=(change-1)*100,
                identical_object_bytes=before[name]["object_sha256"]==final[name]["object_sha256"],
            )
        results[name]=entry
    report=dict(
        before_commit=BEFORE,after_commit=AFTER,hardware=plan["hardware"],
        clang=plan["clang"],boundary=plan["boundary"],blocks=BLOCKS,
        before_qualified=len(before),after_qualified=len(final),
        after_all_seven_mech_c_geomean=math.exp(mean(math.log(x["after_mech_c"]) for x in results.values())),
        cases=results,plan_sha256=digest(path),observations_sha256=digest(observations),
    )
    save(STUDY/"results.json",report)
    for name,item in results.items():
        print(name,item["before_mech_c"],item["after_mech_c"],item["before_over_after"],flush=True)
if __name__=="__main__":
    main()
