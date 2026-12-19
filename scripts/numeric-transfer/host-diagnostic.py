#!/usr/bin/env python3
"""Same-link crossover for allocation strategy and the pre-call cache walk.

Both factors occur outside the call and are relevant to timing methodology.
This comparison has no effect on the frozen campaign or its denominator.
"""
import argparse
import gzip
import json
import math
from pathlib import Path
import random
import runpy
import shutil
from statistics import median

public = runpy.run_path(str(Path(__file__).with_name("public.py")))
h=public["h"]
read,write,check,digest=(h[k] for k in ("read","write","check","digest"))
cases={c["name"]:c for c in read(h["ROOT"]/h["FIXTURE"]/"cases.json")["cases"]}
names=("2mm","3mm","gemm","doitgen","syrk","adi","cholesky","jacobi-1d")
levels=("initial","tight","zeroed","both")
blocks=12


def prepare(args):
    args.out.mkdir(parents=True,exist_ok=False)
    plan={}
    for name in names:
        folder=args.out/name
        src=args.public/name
        copy=folder/"project"
        shutil.copytree(src/"app.project",copy,ignore=shutil.ignore_patterns("application"))
        shutil.copyfile(src/"values.txt",folder/"values.txt")
        record=read(args.public/"public.json")[name]
        check(digest(copy/"entry.o")==record["object"],name)
        original=(copy/"main.rs").read_text()
        # The low two bits vary only the way the storage is obtained. Every
        # mode reads exactly the same number of bytes at the same site.
        text=original.replace("read_inputs(text: &str)","read_inputs(text: &str, tight: bool)")
        text=text.replace("let mut array = Vec::new();",
            "let mut array = if tight { Vec::with_capacity(count) } else { Vec::new() };")
        text=text.replace("let arrays = read_inputs(&text)?;",
            "let flags = args[2].parse::<usize>().unwrap() % 8;\n    let arrays = read_inputs(&text, flags & 1 != 0)?;")
        text=text.replace("let mut cache = Vec::new();","let cache = if flags & 2 != 0 { vec![0f64; n] } else { let mut cache = Vec::new();")
        text=text.replace("cache.resize(n, 0.0f64);","cache.resize(n, 0.0f64); cache };")
        check("let flags =" in text and "Vec::with_capacity" in text and "vec![0f64; n]" in text,"host drift")
        (copy/"main.rs").write_text(text)
        h["run"](["rustc","--edition=2024","--crate-name","mech_compact_app","--cfg",
                  'feature="canonical-native-runtime"',"-C","link-arg=entry.o","main.rs","-o","../app","-O"],copy)
        plan[name]=dict(object=record["object"],executable=digest(folder/"app"),
                        input=digest(folder/"values.txt"),host=digest(copy/"main.rs"),
                        shapes=read(args.reference/name/"receipt.json")["enabled"]["original"]["calls"]["entry"]["shapes"],
                        expected=record["entry"])
    write(args.out/"plan.json",plan)


def measure(root):
    plan=read(root/"plan.json")
    check(not (root/"observations.json").exists(),"comparison already exists")
    jobs=[(name,lane) for name in names for lane in ("entry","whole")]
    rng=random.Random(314159)
    data={name:{lane:[] for lane in ("entry","whole")} for name in names}
    for block in range(blocks):
        rng.shuffle(jobs)
        for name,lane in jobs:
            folder=root/name
            check(digest(folder/"app")==plan[name]["executable"],"different link")
            order=list(range(len(levels)))
            rng.shuffle(order)
            orders=[order[i:]+order[:i] for i in range(len(order))]
            rng.shuffle(orders)
            values={s:[] for s in levels}
            for row in orders:
                for i in row:
                    actual,sec=public["execute"](folder,lane,cases[name],plan[name]["shapes"],32770*1024+i)
                    check(actual==plan[name]["expected"],name)
                    values[levels[i]].append(sec)
            data[name][lane].append(dict(orders=orders,values=values))
        write(root/"observations.json",data)
        print(block+1,flush=True)
    write(root/"statistics.json",analyze(data))


def analyze(data):
    rng=random.Random(314160)
    draws=[rng.choices(range(blocks),k=blocks) for _ in range(5000)]
    report={}
    for name in names:
        for lane in ("entry","whole"):
            obs=data[name][lane]
            check(len(obs)==blocks,name)
            for b in obs:
                for row in b["orders"]+list(zip(*b["orders"])):
                    check(sorted(row)==list(range(4)),name)
                for samples in b["values"].values():
                    check(len(samples)==4 and all(0<v<math.inf for v in samples),name)
            def relative(inds):
                times={k:median(z for j in inds for z in obs[j]["values"][k]) for k in levels}
                return {k:times[k]/times[levels[0]] for k in levels[1:]}
            point=relative(range(blocks))
            samples=[relative(d) for d in draws]
            row=report.setdefault(name,{}).setdefault(lane,{})
            for k in point:
                dist=sorted(s[k] for s in samples)
                row[k]=[point[k],dist[124],dist[4875]]
    return report


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("action",choices=["prepare","measure","verify"])
    for k in ("public","out","reference"):
        p.add_argument("--"+k,type=Path)
    p.add_argument("--archive",type=Path)
    args=p.parse_args()
    if args.action=="prepare":
        prepare(args)
    elif args.action=="measure":
        measure(args.out)
    else:
        if args.out:
            results={k:read(args.out/(k+".json")) for k in ("observations","statistics","plan")}
            if args.archive:
                args.archive.write_bytes(gzip.compress(json.dumps(results,sort_keys=True).encode(),mtime=0))
        else:
            results=json.loads(gzip.decompress(args.archive.read_bytes()))
        check(analyze(results["observations"])==results["statistics"],"mismatch")
        print("verified",len(results["plan"]),"same-binary comparisons")
