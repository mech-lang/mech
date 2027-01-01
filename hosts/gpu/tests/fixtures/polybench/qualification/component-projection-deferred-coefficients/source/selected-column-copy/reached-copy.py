"""Verify the reached selected-column work on exact original/decoded Objects."""
from collections import Counter
from common import *

api_path = SCRATCH/"row-run-projection-suite/count-native.py"
api={}
exec(compile(api_path.read_text(),str(api_path),'exec'),api)
roots={"fold":SCRATCH/"private-fixed-column-fold/qualified/arm/arm.json",
       "copy":HERE/"qualified/arm/arm.json"}
report={}
for role,path in roots.items():
    case=read(path)["inventory"]["cases"]["gramschmidt"]
    assert case["original"]["object"]["sha256"]==case["decoded"]["object"]["sha256"]
    obj=valid(case["original"]["object"])
    phase=read(valid(case["original"]["metadata"]))["numeric_phases"][0]
    ops=api["disassemble"](obj)
    [picked]=[x for x in phase["direct_private_maps"] if x["site"]==84]
    assert picked["placement"]=={"fold":"same-cell","copy":"column-copy"}[role]
    if role=="fold":
        sites={
            0x08ac:"vector_word_load",
            0x08b4:"generic_inner_loop_compare",
            0x08c0:"generic_row_loop_compare",
            0x0634:"geometry_compare",
            0x0648:"geometry_compare",
        }
        for pc,insn in ops.items():
            if 0x0598<=pc<=0x061c and insn["op"]=="str" and "[sp" in insn["args"]:
                sites[pc]="map_frame_store"
    else:
        straight={pc:o for pc,o in ops.items() if 0x05a0<=pc<=0x0690}
        assert all(o["op"] in ("ldr","ldur","str","mov","add") for o in straight.values())
        sites={pc:{"ldr":"vector_word_load","ldur":"vector_word_load","str":"selected_word_store"}[o["op"]]
               for pc,o in straight.items() if o["op"] in ("ldr","ldur","str")}
        assert Counter(sites.values())=={"vector_word_load":20,"selected_word_store":20}
        sites[0x0598]="column_guard"
    exact=api["run_counts"](obj.parent,HERE/"copy-probes"/role,phase["symbol"],sites)
    counts=Counter()
    for s in exact["sites"]:
        counts[s["group"]]+=s["hits_per_call"]
    report[role]={"counts":dict(counts),"Object_sha256":sha(obj),
                  "phase":{"code_bytes":phase["code_bytes"],"stack_bytes":phase["stack_bytes"]}}
a,b=(rec["counts"] for rec in report.values())
assert a["vector_word_load"]==b["vector_word_load"]==b["selected_word_store"]==600
assert a["generic_row_loop_compare"]==600 and a["generic_inner_loop_compare"]==1200
assert a["map_frame_store"]>0 and b["column_guard"]==30
write(HERE/"physical.json",report)
print(json.dumps(report,indent=2))
