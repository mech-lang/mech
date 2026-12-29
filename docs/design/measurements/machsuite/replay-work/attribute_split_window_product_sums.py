"""Measure the SIMD reduction dependencies in emitted arithmetic loops."""
from pathlib import Path
from collections import Counter
import re
import subprocess
import sys

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

parent, trial = sys.argv[1:3]
keys = [k for k,v in read(Path(trial+"-probe-objects/results.json")).items() if v["changed"]]
assert set(keys)=={f"stencil2d/{z}" for z in ("small","stock","large")},keys
out = Path(trial+"-proof")
out.mkdir(exist_ok=True)


def detail(assembly, span):
    lo,hi,ops=span
    depth={}
    max_chain=0
    seen=Counter()
    for pc in range(lo,hi+4,4):
        op,args=assembly[pc]
        regs=re.findall(r"\b[vqd](\d+)\b",args)
        if op.startswith(("smull","mul.4s")) and regs:
            depth[regs[0]]=1
            seen["seed"]+=1
        elif op.startswith(("smlal","mla.4s")) and regs:
            depth[regs[0]]=depth[regs[0]]+1
            seen["accumulate"]+=1
        elif op=="add.4s" and len(regs)==3 and all(r in depth for r in regs[1:]):
            depth[regs[0]]=1+max(depth[regs[1]],depth[regs[2]])
            seen["join"]+=1
        elif op=="mov.16b" and len(regs)==2 and regs[1] in depth:
            depth[regs[0]]=depth[regs[1]]
        elif regs and not op.startswith("st"):
            depth.pop(regs[0],None)
        if depth:
            max_chain=max(max_chain,*depth.values())
    values=list(assembly[i] for i in range(lo,hi+4,4))
    return dict(head=lo,latch=hi,max_chain=max_chain,issued=len(values),operations=dict(seen),
                loads=sum(op.startswith("ld") for op,_ in values),
                stack=sum("[sp" in args for _,args in values))


results={}
for k in keys:
    loc=out/k
    loc.mkdir(parents=True,exist_ok=True)
    results[k]={}
    for side,base in (("before",Path(parent+"-qualified",k,"original")),
                      ("after",Path(trial+"-probe-objects",k))):
        object_path=base/"entry.o"
        meta=read(base/"entry.metadata.json")
        assert digest(object_path)==meta["object_sha256"]
        listing = subprocess.check_output([Path(OBJDUMP).with_name("llvm-nm"),"-n",object_path],text=True)
        choices=[]
        for symbol in re.findall(r"(?m)^[0-9a-f]+ t (_\.Lfn\d+)$",listing):
            text=subprocess.check_output([OBJDUMP,"-d","--disassemble-symbols="+symbol,object_path],text=True)
            code=decode(text)
            for lo,hi,ops in loops(code):
                macs=sum(n for op,n in ops.items() if op.startswith(("smull","smlal")))
                if hi-lo < 768 and macs>=54:
                    choices.append((macs,symbol,text,code,(lo,hi,ops)))
        macs,symbol,text,code,span=max(choices,key=lambda x:x[0])
        assert macs==54, (k,side,macs)
        (loc/(side+".asm")).write_text(text)
        stats=detail(code,span)
        stats.update(symbol=symbol,object_sha256=meta["object_sha256"])
        results[k][side]=stats
        print(k,side,stats,flush=True)
    a,b=results[k].values()
    assert (a["max_chain"],b["max_chain"])==(9,6),k
    assert (a["operations"],b["operations"])==(
        {"seed":6,"accumulate":48},{"seed":12,"accumulate":42,"join":6}),k
write(out/"attribution.json",results)
