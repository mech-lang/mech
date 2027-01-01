#!/usr/bin/env python3
"""Check immutable campaign evidence, then collect it without rerunning any timed actors."""
from collections import Counter
from pathlib import Path
from statistics import median
from itertools import permutations
from math import isfinite, isclose
import argparse, gzip, hashlib, json, random, shutil, subprocess, tarfile

HERE = Path(__file__).resolve().parent
ROOT = Path("/private/tmp/mech-polybench-optimization")
REPO = Path("/Users/cim310/.codex/worktrees/polybench-pr1000/mech")
COMMIT = "e96cc4c0baca28d04b61d693fc1835d1c1254978"
CONTROL = ROOT / "gram-complete-control/control"
FORMS = ("original","decoded")
ARMS = ("previous","candidate")
STANDARD = "da3703a0a02a1dab716641386ff92abaee453d512907aaee7cde93e254b3652b"
CHANGED = "d811dbb081414c83d62396a87a29e25a571158a1f4311e9c8ba488092d6ffdd1"
read = lambda path: json.loads(Path(path).read_bytes())
def sha(path):
    return hashlib.file_digest(Path(path).open("rb"), "sha256").hexdigest()
def dump(path, obj):
    path.write_text(json.dumps(obj, indent=2, sort_keys=True) + "\n")
def close(left,right):
    if isinstance(right,list):
        assert len(left)==len(right)
        for a,b in zip(left,right): close(a,b)
    else:
        assert isclose(left,right,rel_tol=1e-14), (left,right)

def checked_stdout(path, row):
    blocks, samples = {}, []
    for line in path.read_text().splitlines():
        tag,*fields=line.split()
        if tag=="call":
            name,status,origin=fields
            assert name in ("warm","actual") and name not in blocks and (status,origin)==("0","0")
            block=blocks[name]={"bits":bytearray(),"shapes":[]}
        elif tag=="shape": block["shapes"].append(list(map(int,fields)))
        elif tag=="word": block["bits"].extend(bytes.fromhex(fields[0]))
        elif tag=="verified": assert int(fields[0])==2100 and float(fields[1])==0
        elif tag=="sample": samples.append(float(fields[0]))
        else: raise ValueError(line)
    assert samples==[row["seconds"]] and set(blocks)=={"warm","actual"}
    for block in blocks.values():
        assert block["shapes"]==[[20,30],[30,30],[20,30]] and len(block["bits"])==16800
        assert hashlib.sha256(block["bits"]).hexdigest()==row["validated_liveout_sha256"]==STANDARD

def verify_stage(lane, phase):
    whole=lane=="whole"
    folder=HERE/(f"whole-{phase}" if whole else f"prepared/{phase}")
    planfile=folder/"plan.json"
    rawfile=folder/"observations.jsonl"
    plan,result=read(planfile),read(folder/"result.json")
    raw=[json.loads(s) for s in rawfile.read_text().splitlines()]
    roles=("previous","candidate","complete-c") if whole else ("A","B","C")
    if whole:
        assert result["complete"] and result["holdout_observations"]==0
        assert result["plan_sha256"]==sha(planfile) and result["observations_sha256"]==sha(rawfile)
        assert result["evidence"]["sha256"]==sha(folder/"evidence.tar.gz")
        recorded=result
    else:
        assert result["count"]==1 and result["observations"]==72
        assert result["plan"]["sha256"]==sha(planfile) and result["raw"]["sha256"]==sha(rawfile)
        frozen=read(HERE/f"prepared-{phase}-frozen.json")
        assert all(plan[k]==v for k,v in frozen.items())
        recorded=result["programs"]["gramschmidt"]
    schedule=[tuple(x if whole else x["order"]) for x in plan["schedule"]]
    assert len(raw)==72 and len(schedule)==24
    for first in range(0,24,6):
        assert sorted(schedule[first:first+6])==sorted(permutations(roles))
    values={r:[] for r in roles}
    for idx,row in enumerate(raw):
        block,position=divmod(idx,3)
        role=row["actor"]
        assert (row["block"],row["position"],role)==(block,position,schedule[block][position])
        assert isfinite(row["seconds"]) and row["seconds"]>0
        values[role].append(row["seconds"])
        if whole:
            stem=f"{block:02}-{position}-{role}"
            for suffix in ("stdout","stderr"):
                assert sha(folder/(stem+"."+suffix))==row[suffix+"_sha256"]
            checked_stdout(folder/(stem+".stdout"),row)
        else: assert row["case"]=="gramschmidt" and tuple(row["order"])==schedule[block]
    def ratios(indices):
        a,b,c=(median(values[r][i] for i in indices) for r in roles)
        return a/c,b/c,a/b
    estimates=ratios(range(24))
    rng=random.Random(plan["seed"]+1)
    draws=[[] for _ in estimates]
    for _ in range(10000):
        indices=[s+rng.randrange(6) for s in range(0,24,6) for _ in range(6)]
        for d,v in zip(draws,ratios(indices)): d.append(v)
    summary={}
    for name,estimate,draw in zip(("previous_ratio","new_ratio","speedup"),estimates,draws):
        draw.sort()
        summary[name]=estimate
        summary[name+"_interval95"]=[draw[250],draw[9749]]
    summary["speedup_percent"]=(estimates[2]-1)*100
    for key,value in summary.items():
        if key in recorded: close(recorded[key],value)
    if not whole:
        for key,value in result["aggregate"].items(): close(summary[key],value)
    lo,hi=summary["speedup_interval95"]
    summary.update(assessment="gain" if lo>1 else "loss" if hi<1 else "inconclusive",observations=72,seed=plan["seed"])
    return summary
