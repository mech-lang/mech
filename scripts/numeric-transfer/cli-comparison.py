#!/usr/bin/env python3
"""Public-host follow-up. All four actors use one complete, separately archived sequence."""
import argparse
import gzip
import json
from statistics import geometric_mean
from pathlib import Path
import random
import runpy

here=Path(__file__).resolve().parent
s=runpy.run_path(str(here/"campaign.py"))
read,write,check,digest,h=(s[k] for k in ("read","write","check","digest","h"))
BLOCKS=s["BLOCKS"]
SEED=831073
BEFORE="90d0f2feb1150dcacd1fb38bc670eeb89f251585"
AFTER="b4e7c477c61626959ca406f41be5acc60135bb4a"


def measure(args):
    args.out.mkdir(parents=True,exist_ok=False)
    receipts={arm:read(folder/"public.json") for arm,folder in
              (("before",args.original),("after",args.current))}
    controls=read(args.controls/"index.json")["cases"]
    records={"mini":{}}
    jobs={}
    for case in read(h["ROOT"]/h["FIXTURE"]/"cases.json")["cases"]:
        name=case["name"]
        reference=read(args.workers/name/"receipt.json")["enabled"]["original"]
        for lane in s["LANES"]:
            expected=reference["calls"][lane]
            workers={"C":s["c_worker"](lane,controls[name]),
                     "worker":s["actor"](args.workers/reference["worker"],expected,lane)}
            for arm,folder in (("before",args.original),("after",args.current)):
                p=receipts[arm][name]
                check(p["object"]==reference["object"] and p[lane]==expected["liveout_sha256"] and
                      p["reject_shape"] and p["input"]==digest(folder/name/"values.txt"),name)
                workers[arm]=([folder/name/"app"],p["executable"],expected)
            hashes={k:digest(v[0][0]) for k,v in workers.items()}
            check(all(hashes[k]==v[1] for k,v in workers.items()),"binary drift")
            record=dict(hashes=hashes,object=reference["object"],orders=[],observations=[],
                        refs={k:k for k in ("worker","before","after")})
            records["mini"].setdefault(name,{})[lane]=record
            jobs[name,lane]=case,workers,record
    check(len(jobs)==60,"missing job")
    write(args.out/"plan.json",dict(before=BEFORE,after=AFTER,blocks=BLOCKS,seed=SEED,
          worker_driver=digest(args.workers/"objects.json"),hosts=receipts,
          cli_hashes=[digest(args.old_cli),digest(args.new_cli)]))
    rng=random.Random(SEED)
    for block in range(BLOCKS):
        keys=list(jobs)
        rng.shuffle(keys)
        for name,lane in keys:
            case,workers,record=jobs[name,lane]
            roles=list(workers)
            rng.shuffle(roles)
            orders=[roles[i:]+roles[:i] for i in range(len(roles))]
            rng.shuffle(orders)
            samples={k:[] for k in roles}
            for row in orders:
                for role in row:
                    pin=workers[role]
                    if role in ("before","after"):
                        actual,seconds=s["public"]["execute"](pin[0][0].parent,lane,case,pin[2]["shapes"])
                        check(actual==pin[2]["liveout_sha256"],name)
                    else:
                        seconds=s["bench"]["sample"](role,lane,pin,case["expected"])
                    samples[role].append(seconds)
            record["observations"].append(samples)
            record["orders"].append(orders)
        write(args.out/"observations.json",records)
        print("retained",block+1,flush=True)
    for _,workers,_ in jobs.values():
        for cmd,sha,_ in workers.values():
            check(digest(cmd[0])==sha,"binary changed")
    write(args.out/"statistics.json",s["analyze"](records))


def verify(data):
    plan=data["plan"]
    check((plan["before"],plan["after"],plan["blocks"],plan["seed"])==
          (BEFORE,AFTER,BLOCKS,SEED),"wrong plan")
    check(len(data["observations"]["mini"])==30,"missing results")
    for name,lanes in data["observations"]["mini"].items():
        for lane,record in lanes.items():
            check(set(record["hashes"])=={"before","after","worker","C"},name)
            for role in ("before","after"):
                host=plan["hosts"][role][name]
                check(record["hashes"][role]==host["executable"] and record["object"]==host["object"],name)
                check(host[lane]==plan["hosts"]["before"][name][lane] and host["reject_shape"],name)
    check(s["analyze"](data["observations"])==data["statistics"],"incorrect summaries")


def render(data):
    t=runpy.run_path(str(here/"tables.py"))
    result=data["statistics"]["mini"]
    text=["# Public executable follow-up","",
        "The cache walk now begins with a zeroed allocation. Input growth, dimensions, "
        "binding, arithmetic, result handling and timing boundaries are unchanged. "
        "All four executables were measured in the same 24 blocks with balanced order "
        "and 96 observations each. The new CLI is the target of the simultaneous band. "
        "Each row shows Mech/C with marginal 95% limits, then matched speedup relative to "
        "the initial public build. ✓ requires an unrounded upper limit below one. "
        "The qualification worker is included to expose any remaining host differences.",""]
    for lane in s["LANES"]:
        summary=result["summary"][lane]
        workers=[rec[lane]["worker"] for rec in result["cases"].values()]
        worker_ratio=geometric_mean(w[0] for w in workers)
        worker_wins=sum(w[2]<1 for w in workers)
        rows=[]
        sort=lambda item:-item[1][lane]["after"][0]
        for name,rec in sorted(result["cases"].items(),key=sort):
            r=rec[lane]
            joint=r["simultaneous"]
            rows.append([name,*[t["cell"](r[k]) for k in ("worker","before","after")],
                         t["pct"](r["gain_pct"]), (t["band"](*joint)+(" ✓" if joint[1]<1 else "")) if joint else "Unresolved"])
        text+=["## "+("Compiled entry" if lane=="entry" else "Complete call"),"",
            "The public geometric mean moved from "+t["fmt"](summary["before"]["ratio"])+" to "
            +t["fmt"](summary["after"]["ratio"])+". The revised host has "
            +str(summary["after"]["wins"])+"/30 individual and "+str(summary["simultaneous_wins"])+"/30 simultaneous wins. The worker in this comparison measured "
            +t["fmt"](worker_ratio)+" with "+str(worker_wins)+"/30 individual wins.",""]
        text+=t["table"](["Program","Worker / C","Earlier CLI / C","Revised CLI / C","Speedup %","Joint 95%"],rows)
    return "\n".join(text).rstrip()+"\n"


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("action",choices=("measure","verify"))
    for k in ("original","current","controls","workers","out","archive","table","old-cli","new-cli"):
        p.add_argument("--"+k,type=Path)
    args=p.parse_args()
    if args.action=="measure":
        measure(args)
    else:
        if args.out is not None:
            data={k:read(args.out/(k+".json")) for k in ("observations","plan","statistics")}
            args.archive.write_bytes(gzip.compress(json.dumps(data,sort_keys=True).encode(),mtime=0))
        else:
            data=json.loads(gzip.decompress(args.archive.read_bytes()))
        verify(data)
        if args.table:
            args.table.write_text(render(data))
