"""Count new vector writebacks in the other affected optimization actors."""
from collections import Counter
import re
import runpy
from common import *

sys.path.insert(0,str(SCRATCH/"row-run-projection-suite"))
api=runpy.run_path(str(SCRATCH/"row-run-projection-suite/count-native.py"))
b=read(HERE/"qualified/arm/arm.json")
a=read(BASE)
output={}
for name in ("bicg","cholesky","mvt"):
    site_sym="mech_compact_numeric_5" if name=="cholesky" else "mech_compact_closed_v2"
    by_form={}
    for form in ("original","decoded"):
        rec=b["inventory"]["cases"][name][form]
        obj=valid(rec["object"])
        prev=valid(a["inventory"]["cases"][name][form]["object"])
        assert not any(re.search(r"\], #-?\d+",d["args"]) for d in api["disassemble"](prev).values()
            if d["op"] in ("ldr","str") and d["args"].startswith("q"))
        sites={}
        for at,inst in api["disassemble"](obj).items():
            if inst["op"] in ("ldr","str") and re.search(r"^q\d+, \[x\d+\], #(?:0x10|16)$",inst["args"]):
                sites[at]="load" if inst["op"]=="ldr" else "store"
        assert len(sites)==4
        trace=api["run_counts"](obj.parent,HERE/"tile-probes"/name/form,site_sym,sites)
        counts=Counter()
        for site in trace["sites"]:
            counts[site["group"]]+=site["hits_per_call"]
        if name!="cholesky":
            expected={"bicg":84,"mvt":100}[name]
            assert counts=={"load":expected,"store":expected},counts
        else:
            assert counts["load"]>0 and "store" not in counts
        by_form[form]={"object":trace["object_sha256"],"reached":dict(counts),
                       "exact_output_sha256":trace["full_output_sha256"]}
    assert by_form["original"]==by_form["decoded"]
    output[name]=by_form
    print(name,by_form["original"],flush=True)
write(HERE/"writeback-tiles-work.json",output)
