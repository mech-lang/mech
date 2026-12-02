#!/usr/bin/env python3
"""Predeclare or run one balanced whole-entry comparison of the two storage adapters."""
import argparse
import hashlib
import importlib.util
import itertools
import json
import math
import os
from pathlib import Path
import random
import statistics
import subprocess
import tarfile


def read(path):
    return json.loads(path.read_text())


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(path, value):
    with path.open("x") as stream:
        stream.write(json.dumps(value, indent=2, allow_nan=False) + "\n")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("action", choices=("plan","run"))
    p.add_argument("--phase",choices=("screen","confirm"),default="screen")
    p.add_argument("--repo",type=Path,required=True)
    p.add_argument("--qualification",type=Path,required=True)
    p.add_argument("--strict-c",type=Path,required=True)
    p.add_argument("--out",type=Path,required=True)
    args = p.parse_args()
    root, qualification, strict, out = [x.resolve() for x in (args.repo,args.qualification,args.strict_c,args.out)]
    source = Path(__file__).with_name("qualify-polybench-workspace.py")
    spec=importlib.util.spec_from_file_location("qualify_workspace",source)
    tool=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tool)
    receipt = read(qualification/"qualification.json")
    assert receipt["complete"] and receipt["calls_timed"] == 0
    case = receipt["case"]
    fixture = root/"hosts/gpu/tests/fixtures/polybench"
    split = read(fixture/"optimization-protocol.json")
    assert case in split["optimization"]
    data = next(r for r in read(fixture/"cases.json")["cases"] if r["name"]==case)
    expected = data["expected"]
    actor = qualification/"original/score"
    ref = receipt["results"]["original"]["workers"]["score"]
    fingerprint = {
        "qualification_sha256":sha(qualification/"qualification.json"),
        "compiler_sha256":receipt["compiler_sha256"],
        "source_sha256":sha(fixture/(case+".mec")),
        "object_sha256":sha(qualification/"original/entry.o"),
        "worker_sha256":sha(actor), "c_sha256":sha(strict),
        "harness_sha256":sha(Path(__file__)),
        "validation_sha256":sha(source),
    }
    assert fingerprint["source_sha256"] == data["mech_sha256"] == receipt["source_sha256"]
    assert fingerprint["object_sha256"] == receipt["results"]["original"]["object_sha256"]
    assert fingerprint["worker_sha256"] == ref["sha256"]
    assert fingerprint["c_sha256"] == read(fixture/"baseline-m3-mini.json")["runs"][case+"-mini"]["c_binary_sha256"]
    roles = ("system","workspace","strict-c")
    if args.action == "plan":
        out.mkdir(parents=True,exist_ok=False)
        seed = int.from_bytes(hashlib.sha256((case+"/"+args.phase+"/compact-workspace-v1").encode()).digest()[:8],"big")
        rng = random.Random(seed)
        orders = list(itertools.permutations(roles))
        schedule = []
        for epoch in range(4):
            rng.shuffle(orders)
            schedule.extend([list(order) for order in orders])
        plan = {
            "schema":"mech.polybench.compact-workspace-timing-plan.v1","case":case,"phase":args.phase,
            "actors":{role:[str(strict),"1"] if role=="strict-c" else [str(actor),role,"sample"] for role in roles},
            "hashes":fingerprint,"seed":seed,"schedule":schedule,"calls_timed":0,
            "lane":"compact-system-entry versus caller-workspace-entry, normalized to pinned strict C",
            "timing":"one full v2 entry with typed independent inputs, capacity, context prepared and cache flushed; validated live-outs and cleanup follow timer",
            "estimator":"24 per-actor medians; previous system/C and new workspace/C; 10,000 resamples of matched triples stratified by six-block epoch, 2.5th/97.5th percentile speedup bounds",
            "holdout_observations":0,
            "cache_flush_bytes":32770*1024,
            "source_revision":subprocess.check_output(["git","rev-parse","HEAD"],cwd=root,text=True).strip(),
        }
        write(out/"plan.json",plan)
        print(out/"plan.json")
        return
    plan=read(out/"plan.json")
    assert plan["hashes"]==fingerprint and plan["case"]==case and plan["phase"]==args.phase
    schedule=plan["schedule"]
    for at in range(0,24,6):
        assert sorted(map(tuple,schedule[at:at+6]))==sorted(itertools.permutations(roles))
    assert len(schedule)==24
    env={k:v for k,v in os.environ.items() if not k.startswith(("MECH_","DYLD_","LD_"))}
    samples={role:[] for role in roles}
    with (out/"observations.jsonl").open("x") as report:
        for block, order in enumerate(schedule):
            for position, role in enumerate(order):
                cmd=[str(strict),"1"] if role=="strict-c" else [str(actor),role,"sample"]
                assert cmd==plan["actors"][role]
                prefix=f"{block:02}-{position}-{role}"
                stdout, stderr= (out/(prefix+ext) for ext in (".stdout",".stderr"))
                with stdout.open("x") as o,stderr.open("x") as e:
                    subprocess.run(cmd,cwd=root,env=env,stdout=o,stderr=e,timeout=180,check=True)
                if role=="strict-c":
                    actual=json.loads(stdout.read_text().splitlines()[-1])
                    (seconds,)=actual["samples_seconds"]
                    assert len(actual["values"]) == len(expected)
                    assert all(math.isfinite(v) and math.isclose(v,w,rel_tol=1e-10,abs_tol=1e-9) for v,w in zip(actual["values"],expected))
                else:
                    valid=tool.inspect(stdout.read_text(),len(expected),measured=True)
                    seconds=valid["calls"]["actual"].pop("seconds")
                    qualified=ref["actors"][role]["check"]
                    assert valid["calls"] == qualified["calls"] and valid["bounds"] == qualified["bounds"]
                assert math.isfinite(seconds) and seconds>0
                samples[role].append(seconds)
                entry={"block":block,"position":position,"role":role,"seconds":seconds,
                       "stdout_sha256":sha(stdout),"stderr_sha256":sha(stderr)}
                print(json.dumps(entry,allow_nan=False),file=report,flush=True)
    def estimate(indices):
        a,b,c=[statistics.median(samples[role][i] for i in indices) for role in roles]
        return a/c,b/c,a/b
    a,b,s=estimate(range(24))
    rng=random.Random(plan["seed"]+1)
    draws=sorted(estimate([epoch*6+rng.randrange(6) for epoch in range(4) for _ in range(6)])[2] for _ in range(10000))
    low,high=draws[250],draws[9749]
    result={"complete":True,"schema":"mech.polybench.compact-workspace-timing.v1","case":case,
            "phase":args.phase,"lane":plan["lane"],"plan_sha256":sha(out/"plan.json"),
            "observations_sha256":sha(out/"observations.jsonl"),"samples":72,"observations":{role:24 for role in roles},
            "hashes":fingerprint,"previous_ratio":a,"new_ratio":b,"speedup":s,"speedup_percent":100*(s-1),
            "speedup_interval95":[low,high],"assessment":"speedup" if low>1 else "slowdown" if high<1 else "inconclusive",
            "validation":ref["actors"]["workspace"]["check"]["calls"]["actual"],"system_and_workspace_share_object_and_executable":True,
            "global_allocation_counts_diagnostic_only":{role:receipt["results"]["original"]["workers"]["probe"]["actors"][role]["check"]["calls"]["actual"]["global_allocations"] for role in roles[:2]},
            "holdout_observations":0}
    # Keep the proof independent of temporary directories. Save the exact
    # generated Objects, wrapper sources, packets, qualification and timed raw
    # logs. The manifests fingerprint the external executables used on this host.
    archive=out/"evidence.tar.gz"
    with tarfile.open(archive,"x:gz",compresslevel=6) as tar:
        for f in sorted(qualification.rglob("*")):
            if f.is_file() and f.name not in ("score","probe"):
                tar.add(f,arcname="qualification/"+f.relative_to(qualification).as_posix())
        for f in sorted(out.iterdir()):
            if f != archive and f.suffix in (".jsonl",".json",".stdout",".stderr"):
                tar.add(f,arcname="timing/"+f.name)
        for f in (Path(__file__),source,root/"scripts/qualify-polybench-compact-call.py"):
            tar.add(f,arcname="scripts/"+f.name)
        tar.add(fixture/(case+".mec"),arcname="case/"+case+".mec")
    result["evidence"]={"path":archive.name,"sha256":sha(archive),"bytes":archive.stat().st_size}
    write(out/"result.json",result)
    print(json.dumps({k:result[k] for k in ("case","previous_ratio","new_ratio","speedup_percent","assessment")},indent=2))


if __name__=="__main__":
    main()
