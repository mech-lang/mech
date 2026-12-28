"""Predeclare or run a 3mm same-binary crossover. Distinct batches have fresh process samples."""
import argparse
from collections import Counter
import hashlib
import itertools
import json
import math
import os
from pathlib import Path
import platform
import random
import runpy
import subprocess
import tarfile
import time

HERE=Path(__file__).resolve().parent
ORIGINAL=HERE.parent/"affine-diagonal-suite/assembled"
REPO=Path("/Users/cim310/.codex/worktrees/polybench-pr1000/mech")
LABELS={"forward":{"A":"old","B":"new"},"reverse":{"A":"new","B":"old"},
        "old-duplicate":{"A":"old","B":"old"},"new-duplicate":{"A":"new","B":"new"}}
def sha(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def read(p):
    return json.loads(Path(p).read_bytes())
def write(p,obj):
    with Path(p).open("x") as f:print(json.dumps(obj,indent=2,allow_nan=False),file=f)
def seed(text):
    return int.from_bytes(hashlib.sha256(text.encode()).digest()[:8],"big")
def plan():
    official=read(ORIGINAL/"plan.json")
    actor=official["actors"]["whole"]["3mm"]
    assert actor["A"]["argv"]!=actor["B"]["argv"] and actor["A"]["argv"][1:]==actor["B"]["argv"][1:]
    assert actor["A"]["expected"]==actor["B"]["expected"]==actor["C"]["expected"]
    assert actor["A"]["sha256"]==actor["B"]["sha256"]
    for a in actor.values():assert sha(a["argv"][0])==a["sha256"]
    stages=[]
    orders=["".join(x) for x in itertools.permutations("ABC")]
    for repetition in range(3):
        rng=random.Random(seed(f"independent-complete-3mm-crossover-v1/{repetition}"))
        seq={k:sum((rng.sample(orders,6) for _ in range(4)),[]) for k in LABELS}
        if repetition==0:
            seq["forward"]=[x["order"] for x in official["stages"]["optimization-whole"]["schedule"]]
        test_order=[]
        for _ in range(6):
            positions=rng.sample(list(LABELS),4)
            rotations=rng.sample(range(4),4)
            test_order.extend([positions[i:]+positions[:i] for i in rotations])
        assert all(Counter(seq[t])=={p:4 for p in orders} for t in LABELS)
        assert all(Counter(row[i] for row in test_order)=={t:6 for t in LABELS} for i in range(4))
        stages.append([{"block":i,"tests":[{"condition":t,"order":seq[t][i]} for t in test_order[i]]} for i in range(24)])
    sources=official["sources"]
    write(HERE/"plan.json",{"purpose":"isolated, optimization-only 3mm complete-call crossover; diagnostic only",
        "official_plan_sha256":sha(ORIGINAL/"plan.json"),"official_result_sha256":sha(ORIGINAL/"optimization-whole/result.json"),
        "official_raw_sha256":sha(ORIGINAL/"optimization-whole/observations.jsonl"),"original_study_dir":str(ORIGINAL.parent),
        "child_cwd":str(REPO),"sanitization":"same canonical filter removing prefixes MECH_, DYLD_, LD_; one identical dictionary for every actor; PWD fixed to original scoring caller",
        "historical_environment":"The previous study pinned host source and platform and used a common filtered environment; it did not save its variable values.",
        "actors":{"old":actor["A"],"new":actor["B"],"strict-C":actor["C"]},"label_assignments":LABELS,
        "official_validation":sources["validation"],"official_statistics":sources["statistics"],"official_sources":sources,
        "historical_schedule":official["stages"]["optimization-whole"]["schedule"],"schedule":stages,
        "rules":"3 independent 24-block batches. Each batch interleaves four conditions Latin-balanced by condition position. All six actor orders in every six-block epoch; no early stopping. The first forward batch repeats the official 3mm actor order. Only 3mm runs here. Primary per-condition estimator equals the original median/C, ratio of Mech medians, 10,000 paired bootstrap resamples within six-block epochs. Secondary path/ordinal analyses use matched C and epoch-level resampling of complete triples.",
        "required_output":{"shape":[16,22],"verified_cells":352,"warm_and_actual_identical":True},"calls_before_plan":0,
        "plan_generator_sha256":sha(__file__)})
    print(sha(HERE/"plan.json"))

def execute(pin):
    planfile=HERE/"plan.json"
    assert sha(planfile)==pin
    p=read(planfile)
    assert sha(__file__)==p["plan_generator_sha256"]
    refs=p["official_sources"]
    def verified(ref):
        assert sha(ref["path"])==ref["sha256"]
        return ref["path"]
    valid=runpy.run_path(verified(refs["validation"]))["validation"]
    reduction=runpy.run_path(verified(refs["runner"]))["output"]
    actors=p["actors"]
    for a in actors.values():assert sha(a["argv"][0])==a["sha256"]
    env={k:v for k,v in os.environ.items() if not k.startswith(("MECH_","DYLD_","LD_"))}
    env["PWD"]=p["original_study_dir"]
    host={"cwd":p["child_cwd"],"env_pwd":env["PWD"],"machine":platform.machine(),"system":platform.system(),"release":platform.release(),
          "sanitized_environment_sha256":hashlib.sha256(json.dumps(env,sort_keys=True).encode()).hexdigest(),
          "environment_key_count":len(env),"preload_or_mech_overrides":False,"same_environment_all_roles":True,
          "actors":{k:{"argv":a["argv"],"sha256":sha(a["argv"][0]),"inode":os.stat(a["argv"][0]).st_ino,"device":os.stat(a["argv"][0]).st_dev} for k,a in actors.items()}}
    write(HERE/"host.json",host)
    out=HERE/"raw";out.mkdir()
    with (HERE/"observations.jsonl").open("x") as log:
        for batch,blocks in enumerate(p["schedule"]):
            for block in blocks:
                for cpos,test in enumerate(block["tests"]):
                    condition=test["condition"]
                    for pos,label in enumerate(test["order"]):
                        identity="strict-C" if label=="C" else p["label_assignments"][condition][label]
                        actor=actors[identity]
                        start=time.perf_counter_ns()
                        proc=subprocess.run(actor["argv"],cwd=p["child_cwd"],env=env,capture_output=True,check=True,timeout=180)
                        stop=time.perf_counter_ns()
                        name=f"{batch}-{block['block']:02}-{condition}-{label}"
                        (out/(name+".stdout")).write_bytes(proc.stdout)
                        assert not proc.stderr
                        calls=valid(proc.stdout.decode(),352,True)
                        assert all(reduction(c)==actor["expected"] for c in calls.values()) and calls.keys()=={"warm","actual"}
                        seconds=calls["actual"]["seconds"];assert math.isfinite(seconds) and seconds>0
                        x={"batch":batch,"block":block["block"],"condition":condition,"label":label,"identity":identity,
                           "order":test["order"],"ordinal":pos+1,"condition_ordinal":cpos+1,"seconds":seconds,
                           "launch_monotonic_ns":start,"return_monotonic_ns":stop,"load":os.getloadavg(),
                           "sha256":actor["sha256"],"output_sha256":hashlib.sha256(proc.stdout).hexdigest(),"stdout":name+".stdout"}
                        print(json.dumps(x),file=log,flush=True)
    print("Recorded 864 checked calls")
if __name__=="__main__":
    a=argparse.ArgumentParser(description=__doc__);a.add_argument("operation",choices=["plan","run"]);a.add_argument("--pin")
    args=a.parse_args()
    if args.operation=="plan":plan()
    else:execute(args.pin)
