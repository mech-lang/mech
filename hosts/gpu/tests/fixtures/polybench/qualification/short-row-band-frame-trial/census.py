"""Confirm the selected native frame and executed reduction work."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import re
import runpy
import subprocess
import sys
from common import *

counter = SCRATCH / "atax-four-producer-rows/count-native.py"
sys.path.insert(0,str(counter.parent))
native=runpy.run_path(str(counter))
baseline=SCRATCH / "packed-product-continuation/final-qualified"

def inspect(variant, form):
    arm = baseline if variant == "baseline" else HERE/"qualified"
    folder=arm/"entry/2mm"/form
    obj=folder/"entry.o"
    storage=read(folder/"entry.metadata.json")["automatic_matrix_storage"]
    body = storage["short_row_band"]["arithmetic"] if variant=="short" else storage["arithmetic"]
    asm=subprocess.check_output(["xcrun","llvm-objdump","-d","-r",obj],text=True)
    symbol=body["symbol"]
    start=int(re.search(rf"(?m)^([0-9a-f]+) <_{symbol}>:$",asm)[1],16)
    end=start+body["code_bytes"]
    ops=native["disassemble"](obj)
    sites={pc:word["op"] for pc,word in ops.items()
           if start<=pc<end and word["op"] in ("fmul.2d","fadd.2d","ld1r.2d")}
    frame=next(pc for pc,word in ops.items() if start<=pc<end and word["op"]=="sub"
               and word["args"].startswith("sp, sp,"))
    sites[frame]="frame reserve"
    dest=HERE/"reached"/variant/form
    receipt=native["run_counts"](folder,dest,symbol,sites)
    (dest/"object.asm").write_text(asm)
    counts=Counter()
    for site in receipt["sites"]:
        counts[site["group"]]+=site["hits_per_call"]
    return variant,form,{"Object_sha256":sha(obj),"frame_bytes":body["stack_bytes"],
        "code_bytes":body["code_bytes"],"counts":dict(counts),"trace_sha256":sha(dest/"counts.json")}

with ThreadPoolExecutor(3) as pool:
    tests=list(pool.map(lambda pair:inspect(*pair),((a,f) for a in ("baseline","large","short")
                                                   for f in ("original","decoded"))))
record={arm:{form:data for role,form,data in tests if role==arm} for arm in ("baseline","large","short")}
for form in ("original","decoded"):
    a,large,b=(record[arm][form] for arm in record)
    assert a["counts"]==b["counts"] and b["counts"]["frame reserve"]==1
    assert not any(large["counts"].values()) and a["frame_bytes"]-b["frame_bytes"]>=7000
    print(form,a,b)
write(HERE/"physical-work.json",record)
