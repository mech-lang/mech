"""Count actual paired forward IO and bind it to both emitted source forms."""
from collections import Counter
import re
import runpy
from common import *

sys.path.insert(0,str(SCRATCH/"row-run-projection-suite"))
api=runpy.run_path(str(SCRATCH/"row-run-projection-suite/count-native.py"))
plan=read(HERE/"studies/shared-matvec-paired-rows/plan.json")
arm=read(valid(plan["arms"]["B"]))
locations={
    "bicg": (42,38,0x4c8,0x7b0,0x844),
    "mvt": (40,40,0x690,0xa38,0xacc),
}
output={}
for name,(rows,cols,seed,load,store) in locations.items():
    baseline=read(HERE/"baseline-accelerator.json")[name]
    by_form={}
    for form in ("original","decoded"):
        record=arm["inventory"]["cases"][name][form]
        obj=valid(record["object"])
        meta=read(valid(record["metadata"]))
        ops=api["disassemble"](obj)
        assert ops[load]["op"]=="ldr" and ops[store]["op"]==ops[seed]["op"]=="str"
        assert all(ops[at]["args"].startswith("q") for at in (seed,load,store))
        assert ops[load]["args"].split(",")[1:]==ops[store]["args"].split(",")[1:]
        assert not any(desc["op"] in {"ldr","ldur","ldp","str","stur","stp"}
            and re.match(r"^[qd]\d+,",desc["args"]) and re.search(r"\[sp(?:,|\])",desc["args"])
            for at,desc in ops.items() if at<meta["code_bytes"])
        native=api["run_counts"](obj.parent,HERE/"paired-probes"/name/form,"mech_compact_closed_v2",
                                {seed:"seed_store",load:"continued_load",store:"continued_store"})
        counts=Counter()
        for item in native["sites"]:
            counts[item["group"]]+=item["hits_per_call"]
        full=cols//8
        assert counts["seed_store"]==rows//2
        assert counts["continued_load"]==counts["continued_store"]==(rows//2)*(full-1)
        removed=rows*(2*full-1)-sum(counts.values())
        assert removed==(rows//2)*(2*full-1)
        by_form[form]={"object":native["object_sha256"],"native_frame_bytes":meta["stack_bytes"],
                       "native_entry_bytes":meta["code_bytes"],"full_tile_forward_instructions_removed":removed,
                       "full_tile_paired_forward_memory_instructions":dict(counts),
                       "generated_forward_pack_uses":"two ordered adds through UZP1, F64X2 add, UZP2, F64X2 add",
                       "fp_stack_load_or_store_instructions":0}
    assert by_form["original"]==by_form["decoded"]
    output[name]={"previous":baseline,"current":by_form}
    print(name,by_form["original"],flush=True)
write(HERE/"paired-reached-work.json",output)
