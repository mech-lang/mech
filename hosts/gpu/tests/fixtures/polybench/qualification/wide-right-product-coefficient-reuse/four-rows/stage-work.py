"""Bind live product blocks to the three source products in the fixed witness."""
from pathlib import Path
from collections import Counter
import json
import re
from common import HERE, read, write

# The loop labels below identify the observed number of terms and reached
# output tiles. Each group is checked against the source-stage product count.
groups = {
    "baseline": {
        (8,240):"left producer", (12,80):"left producer",
        (2,264):"right producer", (4,96):"right producer", (8,480):"right producer",
        (8,288):"final consumer", (12,72):"final consumer",
    },
    "packed": {
        (8,240):"left producer", (12,80):"left producer",
        (16,192):"right producer", (12,96):"right producer",
        (8,48):"right producer", (6,24):"right producer",
        (8,288):"final consumer", (12,72):"final consumer",
    },
}
physical = read(HERE/"physical-work.json")
data={}
for role in ("baseline","packed"):
    detail = physical[("A" if role=="baseline" else "B")+"-original"]["arithmetic"]
    symbol = detail["symbol"]
    directory=HERE/"reach"/role/"original"
    assembly=(directory/"object.asm").read_text()
    start=int(re.search(rf"(?m)^([0-9a-f]+) <_{symbol}>:$",assembly)[1],16)
    end=start+detail["code_bytes"]
    ops={}
    for position,op,args in re.findall(r"(?m)^\s*([0-9a-f]+):\s+[a-f0-9]{8}\s+(\S+)([^\n]*)",assembly):
        position=int(position,16)
        if start<=position<end:
            ops[position]=(op,args)
    split={start,end}
    for position,(op,args) in ops.items():
        if op=="b" or op.startswith(("b.","cb","tb")):
            split.add(position+4)
            target=re.search(r"0x([0-9a-f]+) <",args)
            if target and start<=int(target[1],16)<end:
                split.add(int(target[1],16))
    samples={site["object_offset"]:site["hits_per_call"] for site in read(directory/"counts.json")["sites"]}
    totals={}
    blocks={}
    positions=sorted(split)
    for begin,stop in zip(positions,positions[1:]):
        products=[at for at in range(begin,stop,4) if ops[at][0]=="fmul.2d"]
        if not products:
            continue
        hits=samples[products[0]]
        if not hits:
            continue
        key=(len(products),hits)
        assert all(samples[ip]==hits for ip in products), (role,begin)
        stage=groups[role][key]
        terminal=ops[stop-4][1]
        target=re.search(r"0x([0-9a-f]+) <",terminal)
        assert target and int(target[1],16)<=begin
        loop_head=int(target[1],16)
        blocks[str(begin-start)]={"stage":stage,"loop_head_offset":loop_head-start,"block_end_offset":stop-start,
                                  "hits":hits,"products_per_visit":len(products)}
        acc=totals.setdefault(stage,Counter())
        acc["multiplies"]+=len(products)*hits
        acc["visits"]+=hits
        acc["reduction body instructions"]+=(stop-begin)//4*hits
        for address in range(begin, stop, 4):
            op, args = ops[address]
            if op in {"ld1r.2d", "dup.2d"}:
                acc[op] += hits
            if op in {"ldr", "ldur", "ldp", "str", "stur", "stp"} and re.match(r"\s*[dq]\d+,", args):
                width = 2 if op.endswith("p") else 1
                stack = bool(re.search(r"\[(?:sp|x29)\b", args))
                bank = "stack" if stack else ("scalars" if args.lstrip().startswith("d") else "vectors")
                transfer = "loads" if op.startswith("ld") else "stores"
                acc[f"{bank} {transfer}"] += hits*width
    assert {stage:counts["multiplies"] for stage,counts in totals.items()}=={
        "left producer":2880,"right producer":4752,"final consumer":3168,
    }
    data[role]={"blocks":blocks,"stage_totals":totals}
    print(role,totals)
write(HERE/"stage-work.json",data)
