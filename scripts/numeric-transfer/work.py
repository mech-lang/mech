#!/usr/bin/env python3
"""Derive a successful-path work census from the actual linked object inputs on arm64."""
import argparse
from collections import Counter
from pathlib import Path
import re
import runpy
import subprocess

h = runpy.run_path(str(Path(__file__).resolve().parents[1]/"qualify-polybench-proofs.py"))
check, read, digest = (h[k] for k in ("check","read","digest"))


def inspect(folder,name,case):
    rec = read(folder/name/"receipt.json")["enabled"]["original"]
    location = folder/rec["worker"]
    obj = location/"entry.o"
    check(digest(obj)==rec["object"],name)
    selection, = read(location/"entry.metadata.json")["selected_gram_epilogues"]
    check(selection["includes_diagonal"],name)
    n,k = case["inputs"]["A"]["shape"]
    check(case["inputs"]["C"]["shape"]==[n,n] and k%2==0, "need even reductions")
    width, products = selection.get("output_group",2), selection.get("products",1)
    output = subprocess.check_output(["otool","-tvV",str(obj)],text=True)
    lines = output.splitlines()[2:]
    check("selected_" in lines[0],name)
    instructions,loops,totals = {},[],Counter()
    for line in lines[1:]:
        match = re.match(r"^([0-9a-f]+)\s+(.+)",line)
        if not match:
            break
        pc, code = int(match[1],16),match[2]
        instructions[pc] = code
        branch = re.search(r"^cbnz\s+x\d+, 0x([0-9a-f]+)$",code)
        if not branch or int(branch[1],16)>=pc:
            continue
        start = int(branch[1],16)
        body = [instructions[i] for i in range(start,pc+1,4)]
        outputs = sum(t.startswith("fmul.2d") for t in body)
        if not outputs:
            continue
        check(outputs in (4,2,1) and outputs<=width,body)
        groups = sum((prefix if width==outputs else prefix%(2*outputs))//outputs
                     for prefix in range(1,n+1))
        loads = sum(bool(re.match(r"ldr\s+q",t)) for t in body)
        check(loads==outputs+1 and not any("fmadd" in t or "fmla" in t for t in body),body)
        adds = sum(2 if t.startswith("fadd.2d") else int(t.startswith("fadd")) for t in body)
        check(adds==2*outputs,body)
        trips = groups*(k//2)
        totals.update(vector_loads=loads*trips,load_bytes=loads*trips*16,
                      ordered_additions=adds*trips,products=2*outputs*trips,
                      instructions=len(body)*trips,conditional_branches=trips)
        loops.append(dict(pc=hex(start),cells=outputs,groups=groups,trips=trips,body=body))
    check(totals["products"]==products*k*n*(n+1)//2, "unexpected lowering")
    return dict(object=rec["object"],symbol=lines[0].strip("_:"),selection=selection,
                loops=loops,inner_loops=dict(totals))


if __name__=="__main__":
    p=argparse.ArgumentParser()
    for k in ("before","after","out"):
        p.add_argument("--"+k,type=Path,required=True)
    args=p.parse_args()
    census={}
    for case in read(h["ROOT"]/h["FIXTURE"]/"cases.json")["cases"]:
        name=case["name"]
        if name in ("syrk","syr2k"):
            census[name]={arm:inspect(getattr(args,arm),name,case) for arm in ("before","after")}
    h["write"](args.out,census)
