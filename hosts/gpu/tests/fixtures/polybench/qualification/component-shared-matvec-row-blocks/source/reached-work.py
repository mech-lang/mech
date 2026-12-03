"""Count visits to the register-panel schedules and the actual spill instructions."""
from collections import Counter
import re
import runpy
from common import *

sys.path.insert(0,str(SCRATCH/"row-run-projection-suite"))
api=runpy.run_path(str(SCRATCH/"row-run-projection-suite/count-native.py"))
plan=read(HERE/"studies/shared-matvec-row-blocks/plan.json")
arm=read(valid(plan["arms"]["B"]))
markers={
    "bicg": {0x1100: "full_panel_pair", 0x838: "half_panel_pair"},
    "mvt": {0x138c: "full_panel_pair", 0xa04: "half_panel_pair"},
}
baseline=read(HERE/"baseline-accelerator.json")
results={}
for name,(rows,cols) in {"bicg": (42,38), "mvt": (40,40)}.items():
    by_form={}
    for form in ("original","decoded"):
        rec=arm["inventory"]["cases"][name][form]
        obj=valid(rec["object"])
        meta=read(valid(rec["metadata"]))
        ops=api["disassemble"](obj)
        sites=dict(markers[name])
        for at in sites:
            assert ops[at]["op"]=="fadd.2d", ops[at]
        for at,desc in ops.items():
            if at>=meta["code_bytes"]:
                break
            if not re.search(r"\[sp(?:,|\])",desc["args"]):
                continue
            if not re.match(r"^[qd]\d+,",desc["args"]):
                continue
            op=desc["op"]
            if op not in {"ldr","ldur","ldp","str","stur","stp"}:
                continue
            size=(2 if desc["args"][0]=="q" else 1)*(2 if op in {"ldp","stp"} else 1)
            memory="load" if op in {"ldr","ldur","ldp"} else "store"
            sites[at]=f"fp_stack_{memory}_words_{size}"
        dest=HERE/"probes"/name/form
        counted=api["run_counts"](obj.parent,dest,"mech_compact_closed_v2",sites)
        total=Counter()
        for item in counted["sites"]:
            key=item["group"]
            if key.startswith("fp_stack_"):
                label,n=key.rsplit("_",1)
                total[label]+=int(n)*item["hits_per_call"]
            else:
                total[key]+=item["hits_per_call"]
        assert total["full_panel_pair"]==(rows//16)*(cols//2)
        assert total["half_panel_pair"]==(rows%16//8)*(cols//2)
        by_form[form]={"object":counted["object_sha256"],"counts":dict(total),
                      "stack_frame_bytes":meta["stack_bytes"],"generated_entry_bytes":meta["code_bytes"]}
    assert by_form["original"]==by_form["decoded"]
    original=by_form["original"]
    n=cols//8+(cols%8)//2+cols%2
    groups=rows//16+(rows%16)//8+int(rows%8>0)
    words_removed=2*(rows-rows%8)*(n-1)
    words_added=3*cols*(groups-1)
    baseline_form=baseline[name]["original"]
    assert 2*baseline_form["forward_load"]==2*rows*(n-1)
    results[name]={"baseline":baseline[name],"row_panel":by_form,
        "traffic_model":{"forward_partial_words_removed":words_removed,
                         "reverse_partial_and_forward_weight_words_added":words_added,
                         "words_saved_before_spills":words_removed-words_added}}
    print(name,original,flush=True)
write(HERE/"reached-work.json",results)
