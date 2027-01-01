"""Estimate crossover effects and verify every warm/actual output of fresh and historic actors."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import random
import runpy
from statistics import median
import sys
import tarfile
from crossover import LABELS, seed
ROOT=Path(__file__).resolve().parent

def read(p): return json.loads(Path(p).read_bytes())
def digest(x): return hashlib.sha256(x).hexdigest()
def effect(x):return round(100*(x-1),3)

def counts(rows):
    phases={key:{r:[] for r in "ABC"} for key in {(q["batch"],q["condition"]) for q in rows}}
    for r in rows:
        v=phases[(r["batch"],r["condition"])][r["label"]]
        assert len(v)==r["block"]
        v.append(r["seconds"])
    return phases

def path_effect(blocks, which, reps, key):
    def point(ids):
        left=[];right=[]
        for b in ids:
            for l,r in blocks[b][which]:
                left.append(l);right.append(r)
        return median(left)/median(right)
    n=len(blocks);np=n//24
    assert n==np*24
    est=point(range(n));rng=random.Random(seed(key))
    draws=sorted(point([ep*6+rng.randrange(6) for ep in range(n//6) for _ in range(6)]) for _ in range(reps))
    return {"factor":est,"speedup_percent":100*(est-1),"interval95":[draws[int(.025*reps)],draws[int(.975*reps)-1]],"blocks":n}

def triples(rows):
    out={}
    for r in rows:
        k=r["batch"],r["block"]
        dst=out.setdefault(k,{}).setdefault(r["condition"],[])
        dst.append(r)
    result=[]
    for grouping in out.values():
        block={"path":[],"label":[],"order":[]}
        for case,triple in grouping.items():
            assert len(triple)==3 and len({r["label"] for r in triple})==3
            a,b,c=sorted(triple,key=lambda r:r["label"])
            scale=c["seconds"];ab=(a["seconds"]/scale,b["seconds"]/scale)
            if a["identity"]!=b["identity"]:
                block["path"].append(ab if a["identity"]=="old" else ab[::-1])
            else:
                block["label"].append(ab)
                block["order"].append(ab if a["ordinal"]<b["ordinal"] else ab[::-1])
        result.append(block)
    return result

def main():
    p=read(ROOT/"plan.json")
    portable=(ROOT/"source").is_dir()
    sources={k:ROOT/"source"/Path(v["path"]).name if portable else Path(v["path"]) for k,v in p["official_sources"].items() if k in ("validation","statistics","runner")}
    for k,v in sources.items():assert digest(v.read_bytes())==p["official_sources"][k]["sha256"]
    validation=runpy.run_path(str(sources["validation"]))["validation"]
    output=runpy.run_path(str(sources["runner"]))["output"]
    stats=runpy.run_path(str(sources["statistics"]))["estimate"]
    rows=[json.loads(l) for l in (ROOT/"observations.jsonl").read_text().splitlines()]
    assert len(rows)==864 and len({r["stdout"] for r in rows})==864
    expect=[(i,b["block"],t["condition"],label,j+1) for i,bs in enumerate(p["schedule"]) for b in bs for t in b["tests"] for j,label in enumerate(t["order"])]
    assert [(r["batch"],r["block"],r["condition"],r["label"],r["ordinal"]) for r in rows]==expect
    payload=tarfile.open(ROOT/"outputs.tar.gz","r:gz") if portable else None
    if payload is not None:
        contents={member.name:payload.extractfile(member).read() for member in payload.getmembers()}
        payload.close()
    else:
        contents={}
    for r in rows:
        name=r["stdout"]
        raw=contents["fresh/"+name] if portable else (ROOT/"raw"/name).read_bytes()
        assert digest(raw)==r["output_sha256"]
        ref=p["actors"][r["identity"]]
        calls=validation(raw.decode(),352,True)
        assert r["sha256"]==ref["sha256"] and r["seconds"]==calls["actual"]["seconds"]
        assert all(output(c)==ref["expected"] for c in calls.values())
    history=read(ROOT/"historical.json")
    for r in history["rows"]:
        f=f'{r["block"]:02}-3mm-{r["actor"]}.stdout'
        raw=contents["official/"+f] if portable else (Path(p["original_study_dir"])/"assembled/optimization-whole"/f).read_bytes()
        assert digest(raw)==r["stdout_sha256"]
        c=validation(raw.decode(),352,True)
        assert c["actual"]["seconds"]==r["seconds"] and all(output(x)==p["actors"]["old"]["expected"] for x in c.values())
    phases=counts(rows)
    comparisons={}
    for (batch,cond),observations in sorted(phases.items()):
        comparisons.setdefault(batch,{})[cond]=stats({"3mm":observations},["3mm"],random.Random(seed(f"bootstrap/{batch}/{cond}")),False)["programs"]["3mm"]
    extra={}
    blocks=triples(rows)
    for name in ("path","label","order"):
        extra[name]=path_effect(blocks,name,4000,"stratified all/"+name)
    orig=history["rows"]
    byrole={k:[r for r in orig if r["actor"]==k] for k in "ABC"}
    repeated=stats({"3mm":{k:[r["seconds"] for r in v] for k,v in byrole.items()}},["3mm"],random.Random(history["seed"]+1),False)["programs"]["3mm"]
    assert repeated==history["official_row"]
    split={}
    for k in "AB":
        split[k]={"first_half_ratio":median(r["seconds"] for r in byrole[k][:12])/median(r["seconds"] for r in byrole["C"][:12]),
                  "second_half_ratio":median(r["seconds"] for r in byrole[k][12:])/median(r["seconds"] for r in byrole["C"][12:]),
                  "at_least_2x_matched_block_C":sum(r["seconds"] >= 2*byrole["C"][r["block"]]["seconds"] for r in byrole[k]),
                  "ordinal_counts":dict(Counter(r["ordinal"] for r in byrole[k]))}
    paired=sum(b["seconds"]>a["seconds"] for a,b in zip(byrole["A"],byrole["B"]))
    ds={"scope":"optimization-only diagnostic; official row stays as measured","plan_sha256":digest((ROOT/"plan.json").read_bytes()),
        "official_row":repeated,"official_distribution":split,"official_new_slower_blocks":paired,"diagnostic_batches":comparisons,
        "pooled_c_normalized_effects":extra,"samples_verified":len(rows),"historical_samples_verified":len(orig),
        "uncertainty":"Per-condition estimates use standard 10,000-draw paired epoch bootstrap. Pooled descriptive estimates (4,000 draws) normalize each Mech sample to the C sample in the same triple, resample complete blocks within each 6-block epoch and independent batch. Path is old/new on distinct-path conditions, label is A/B on duplicates, order is first/second Mech call on duplicates."}
    serial=json.dumps(ds,indent=2,allow_nan=False)+"\n"
    if "--verify" in sys.argv:
        assert serial==(ROOT/"analysis.json").read_text()
    else:(ROOT/"analysis.json").write_text(serial)
    print("Historical A→B: ",repeated,"; new slower blocks",paired,"/24")
    for batch,cs in comparisons.items():
        for c,x in cs.items():
            print(batch,c, f"{x['previous_ratio']:.3f} -> {x['new_ratio']:.3f} xC, {x['speedup_percent']:+.2f}%",[effect(v) for v in x["speedup_interval95"]])
    for k,x in extra.items(): print(k,effect(x["factor"]),[effect(v) for v in x["interval95"]])
if __name__=="__main__":main()
