"""Verify the exact ordered SIMD loop and count reached pairs on both source forms."""
import runpy
from common import *

sys.path.insert(0,str(SCRATCH/"row-run-projection-suite"))
api=runpy.run_path(str(SCRATCH/"row-run-projection-suite/count-native.py"))
a=read(BASE)
b=read(HERE/"qualified/arm/arm.json")
observations={}
for role,arm in (("A",a),("B",b)):
    for form in ("original","decoded"):
        case=arm["inventory"]["cases"]["durbin"][form]
        obj=valid(case["object"])
        meta=read(valid(case["metadata"]))
        phase,=meta["numeric_phases"]
        assert phase["symbol"]=="mech_compact_numeric_4"
        dis=api["disassemble"](obj)
        expected={
            "A":["ldur","ldr","sub","add","sub","ext.16b","fmul.2d","fadd","mov","fadd","cmp","b.eq","mov","b"],
            "B":["ldur","ldr","sub","sub","add","ext.16b","fmul.2d","fadd","mov","fadd","cbnz"],
        }
        addresses=range(0x184,0x184+4*len(expected[role]),4)
        assert [dis[at]["op"] for at in addresses]==expected[role], [dis[at] for at in addresses]
        work=api["run_counts"](obj.parent,HERE/"probes"/role/form,phase["symbol"],
            {0x184:"paired_products",**({0x1b4:"backedge_move"} if role=="A" else {})})
        visits={r["group"]:r["hits_per_call"] for r in work["sites"]}
        assert visits["paired_products"]==380
        if role=="A":
            assert visits["backedge_move"]==342
        per_pair=len(expected[role])
        total=visits["paired_products"]*per_pair-(2*(380-visits["backedge_move"]) if role=="A" else 0)
        observations[role+"/"+form]={"object_sha256":work["object_sha256"],
            "checked_output_sha256":work["full_output_sha256"],"paired_terms":visits["paired_products"]*2,
            "reached_pair_loop_instructions":total,"pair_instructions_on_continuation":per_pair,
            "phase_code_bytes":phase["code_bytes"],"phase_stack_bytes":phase["stack_bytes"],
            "assembly":[dis[at] for at in addresses]}
        print(role,form,total,work["object_sha256"],flush=True)
assert observations["A/original"]==observations["A/decoded"]
assert observations["B/original"]==observations["B/decoded"]
assert observations["A/original"]["checked_output_sha256"]==observations["B/original"]["checked_output_sha256"]
assert observations["A/original"]["reached_pair_loop_instructions"]-observations["B/original"]["reached_pair_loop_instructions"]==1064
c=read(C_INDEX)["cases"]["durbin"]["strict_kernel"]
assert c["sha256"]==read(FIXTURE/"baseline-m3-mini.json")["runs"]["durbin-mini"]["c_binary_sha256"]
valid(c)
write(HERE/"countdown-work.json",{"arms":observations,"strict_C_kernel_sha256":c["sha256"],
     "reached_instructions_removed":1064,"scope":"SIMD dot pair bodies only"})
