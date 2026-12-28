"""Count the exact reached stitched update and dot in the scored private phase."""
import re
import runpy
from common import *

probe=runpy.run_path(str(HERE/"count-native.py"))
old=read(SCRATCH/"projection-column-pairs/physical-work.json")["A"]
out={"A":old,"B":{}}
for form in ("original","decoded"):
    folder=HERE/"qualified/entry/gramschmidt"/form
    obj=folder/"entry.o"
    candidate=read(HERE/"qualified/arm/arm.json")["inventory"]["cases"]["gramschmidt"][form]
    assert candidate["object"]["sha256"]==sha(obj)=="f1673bb67ad00738b5791a4b847ae82e1e091e40d60a5bff3c28b93488b018b4"
    phase,=read(folder/"entry.metadata.json")["numeric_phases"]
    symbol=phase["symbol"]
    start=probe["MACH"]["symbol"](HERE,obj,symbol)
    ops=probe["disassemble"](obj)
    groups={}
    for pc,inst in ops.items():
        if not 0x1a94<=pc-start<0x1c88:
            continue
        op=inst["op"]
        args=inst["args"]
        if op in ("fmul.2d","fadd.2d","fsub.2d"):
            groups[pc]=op
        elif op in ("ldr","str","ldp","stp"):
            groups[pc]=("spill " if "[sp" in args else "factor ")+op
    workdir=HERE/"reach"/form
    trace=probe["run_counts"](folder,workdir,symbol,groups)
    counts={}
    for site in trace["sites"]:
        group=site["group"]
        counts[group]=counts.get(group,0)+site["hits_per_call"]
    assert counts["fadd.2d"]==counts["fsub.2d"]==3920 and counts["fmul.2d"]==7840, counts
    assert counts["spill str"]==2156, counts
    assert trace["full_output_sha256"]==old[form]["liveout_sha256"]
    out["B"][form]={"object_sha256":sha(obj),"counts":counts,
                    "trace_sha256":sha(workdir/"counts.json"),"liveout_sha256":trace["full_output_sha256"],
                    "code_bytes":phase["code_bytes"],"stack_bytes":phase["stack_bytes"]}
    print(form,counts,flush=True)
write(HERE/"physical-work.json",out)
