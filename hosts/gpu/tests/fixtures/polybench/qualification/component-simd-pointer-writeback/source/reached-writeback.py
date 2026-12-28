"""Count the reached Durbin pair-body loops without modifying their inputs."""
import re
import runpy
from common import *

sys.path.insert(0,str(SCRATCH/"row-run-projection-suite"))
api=runpy.run_path(str(SCRATCH/"row-run-projection-suite/count-native.py"))
arms={"A":read(BASE),"B":read(HERE/"qualified/arm/arm.json")}
stats={}
prefix={
    "A":(0x184,0x188,11),
    "B":(0x188,0x18c,9),
}
ops={"A":["ldur","ldr","sub","sub","add","ext.16b","fmul.2d","fadd","mov","fadd","cbnz"],
     "B":["ldr","ldr","sub","ext.16b","fmul.2d","fadd","mov","fadd","cbnz"]}
for role,arm in arms.items():
    first,second,length=prefix[role]
    for form in ("original","decoded"):
        rec=arm["inventory"]["cases"]["durbin"][form]
        obj=valid(rec["object"])
        meta=read(valid(rec["metadata"]))
        phase,=meta["numeric_phases"]
        dis=api["disassemble"](obj)
        sequence=[dis[at] for at in range(first,first+4*length,4)]
        assert [op["op"] for op in sequence]==ops[role],sequence
        if role=="B":
            assert all(op["args"].startswith("q") for op in sequence[:2])
            assert re.search(r"\], #-(?:0x10|16)$",sequence[0]["args"]),sequence[:2]
            assert re.search(r"\], #(?:0x10|16)$",sequence[1]["args"]),sequence[:2]
        trace=api["run_counts"](obj.parent,HERE/"probes"/role/form,phase["symbol"],
                                {first:"reverse_pairs",second:"forward_pairs"})
        hits={site["group"]:site["hits_per_call"] for site in trace["sites"]}
        assert hits=={"reverse_pairs":380,"forward_pairs":380},hits
        stats[role+"/"+form]={"object":trace["object_sha256"],
            "exact_output_sha256":trace["full_output_sha256"],"vector_pairs":hits["forward_pairs"],
            "dot_body_instructions":hits["forward_pairs"]*length,
            "code_bytes":phase["code_bytes"],"frame_bytes":phase["stack_bytes"],"body":sequence}
        print(role,form,stats[role+"/"+form]["dot_body_instructions"],flush=True)
assert stats["A/original"]==stats["A/decoded"]
assert stats["B/original"]==stats["B/decoded"]
assert stats["A/original"]["exact_output_sha256"]==stats["B/original"]["exact_output_sha256"]
assert stats["A/original"]["dot_body_instructions"]-stats["B/original"]["dot_body_instructions"]==760

strict=read(C_INDEX)["cases"]["durbin"]["strict_kernel"]
control=valid(strict)
assert strict["sha256"]==read(FIXTURE/"baseline-m3-mini.json")["runs"]["durbin-mini"]["c_binary_sha256"]
asm=subprocess.check_output(["otool","-tvV",control],text=True)
start=asm.index("0000000100002ac4")
c_lines=asm[start:].splitlines()[:9]
assert [line.split()[1] for line in c_lines]==["ldr","ldr","ext.16b","fmul.2d","mov","fadd","fadd","subs","b.ne"]
(HERE/"strict-C-pair-loop.asm").write_text("\n".join(c_lines)+"\n")
write(HERE/"writeback-work.json",{"arms":stats,"strict_C_kernel_sha256":strict["sha256"],
    "strict_C_pair_body_instructions":9,
    "reached_instructions_removed":760,"scope":"paired ordered SIMD dot body"})
