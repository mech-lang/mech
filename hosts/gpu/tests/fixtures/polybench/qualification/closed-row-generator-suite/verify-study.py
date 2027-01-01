#!/usr/bin/env python3
"""Independently check schedule, artifacts and stratified paired estimates from recorded observations."""
from collections import Counter
from hashlib import sha256
from itertools import permutations
from math import exp,isclose,isfinite,log
from pathlib import Path
from random import Random
from statistics import mean,median
import json,sys

def digest(p):return sha256(p.read_bytes()).hexdigest()
def read(p):return json.loads(p.read_bytes())
def close(a,b):assert isclose(a,b,rel_tol=1e-13),(a,b)
def checked(a,b):
    for k in ("previous_ratio","new_ratio","speedup_percent"):close(a[k],b[k])
    for i in range(2):close(a["speedup_interval95"][i],b["speedup_interval95"][i])

def verify(d):
    freeze=read(d/"freeze.json");selection=read(d/"selection.json");binding=read(d/"binding.json")
    assert (d/"frozen-sha256.txt").read_text().strip()==digest(d/"freeze.json")
    assert freeze["candidate_commit"]==read(d/"build.json")["source_commit"]
    assert freeze["candidate_build_receipt"]["sha256"]==digest(d/"build.json")
    assert selection["holdout_observations"]==freeze["holdout_observations_before_freeze"]==0
    assert selection["qualified_forms_per_arm"]==60 and selection["all_qualified"]
    assert selection["source"]=="optimization15 evidence only"
    assert freeze["selection"]["sha256"]==digest(d/"selection.json")
    assert freeze["binding"]["sha256"]==digest(d/"binding.json") and freeze["intent"]["sha256"]==digest(d/"intent.json")
    assert freeze["milestone"]["sha256"]==digest(d/"optimization/result.json")
    assert binding["changed"]==binding["expected"]==binding["decoded_changed"]==binding["changed_workers"]
    assert binding["changed"]==read(d/"intent.json")["expected_changed_optimization"]==["deriche"]
    for expected,local in read(d/"evidence/index.json").items():
        assert sha256((d/local).read_bytes()).hexdigest()==expected
    namesets=[]
    armq={}
    for role in ("A","B"):
        qpath=d/"qualification"/(role+".json"); q=read(qpath);armq[role]=q
        assert digest(qpath)==binding["arms"][role]["qualification"][0]["sha256"]
        assert freeze["arms"][role]["compiler"]["sha256"]==q["compiler_sha256"]
        assert len(q["cases"])==30
    if 'compiler_sha256' in read(d/"build.json"):
        assert read(d/"build.json")["compiler_sha256"]==armq["B"]["compiler_sha256"]
    for case,record in armq["A"]["cases"].items():
        ref=record["original"]["calls"]["actual"]
        for q in armq.values():
            for f in ("original","decoded"):
                for call in ("warm","actual"):
                    cur=q["cases"][case][f]["calls"][call]
                    assert cur["status"]==0
                    for k in ("status","origin","shapes","cells","liveout_sha256","max_absolute_error"):assert ref[k]==cur[k]
    for group in ("screen","confirm","optimization","holdout"):
        p=d/group; plan=read(p/"plan.json"); res=read(p/"result.json")
        assert digest(p/"plan.json")==res["plan"]["sha256"] and digest(p/"observations.jsonl")==res["raw"]["sha256"]
        assert plan["intent"]["sha256"]==digest(d/"intent.json") and plan["binding"]["sha256"]==digest(d/"binding.json")
        names=plan["scope"]; assert len(set(names))==len(names)
        assert len(names)==(1 if group in ("screen","confirm") else 15)
        if group in ("optimization","holdout"): namesets.append(set(names))
        if group=="holdout":
            assert plan["freeze"]["sha256"]==digest(d/"freeze.json")
            assert plan["actor_hashes"]==freeze["holdout_actors"]
            assert all(plan[k]==freeze["plan"][k] for k in ("schedule","blocks","seed","scope"))
            assert freeze["created_unix"]<=plan["start_unix"] and "programs" not in res
        else:
            assert plan["actor_hashes"]=={n:binding["optimization_actor_hashes"][n] for n in names}
            assert res["finish_unix"]<=freeze["created_unix"]
            frozen=read(p/"frozen.json"); assert all(plan[k]==v for k,v in frozen.items())
        for name,actors in plan["actor_hashes"].items():
            for role in ("A","B"):
                form=armq[role]["cases"][name]["original"]
                assert actors[role]=={"worker":form["worker_sha256"],"object":form["object_sha256"]}
        rows=[json.loads(s) for s in (p/"observations.jsonl").read_text().splitlines()]
        assert len(rows)==res["observations"]==72*len(names) and res["count"]==len(names)
        series={n:{r:[] for r in "ABC"} for n in names}
        for e in range(4):
            assert sorted(b["order"] for b in plan["schedule"][6*e:6*e+6])==sorted("".join(p) for p in permutations("ABC"))
        iterator=iter(rows)
        for ib,b in enumerate(plan["schedule"]):
            assert set(b["cases"])==set(names) and len(b["cases"])==len(names)
            for name in b["cases"]:
                for pos,role in enumerate(b["order"]):
                    row=next(iterator)
                    assert (row["case"],row["block"],row["position"],row["order"],row["actor"])==(name,ib,pos,b["order"],role)
                    assert isfinite(row["seconds"]) and row["seconds"]>0
                    series[name][role].append(row["seconds"])
        def ratios(indices):
            terms={}
            for name in names:
                a,b,c=(median(series[name][r][i] for i in indices) for r in "ABC")
                terms[name]=(a/c,b/c,a/b)
            return terms
        def geomean(x):return exp(mean(log(t) for t in x))
        raw=ratios(range(24))
        sample={k:[] for k in names} if group!="holdout" else {}
        agg=[]
        rng=Random(plan["seed"]+1)
        for _ in range(10000):
            indices=[start+rng.randrange(6) for start in range(0,24,6) for _ in range(6)]
            draw=ratios(indices)
            agg.append(geomean(t[2] for t in draw.values()))
            for k in sample:sample[k].append(draw[k][2])
        def summary(point,draws):
            a,b,s=point; draws.sort()
            return {"previous_ratio":a,"new_ratio":b,"speedup_percent":(s-1)*100,"speedup_interval95":[draws[250],draws[9749]]}
        checked(res["aggregate"],summary([geomean(v[i] for v in raw.values()) for i in range(3)],agg))
        for n in sample: checked(res["programs"][n],summary(raw[n],sample[n]))
    assert len(namesets[0] | namesets[1])==30 and namesets[0].isdisjoint(namesets[1])
    print("Verified 2,304 scheduled observations, all reported estimates, 120 qualifications and candidate freeze.")

if __name__=="__main__":verify(Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).resolve().parent)
