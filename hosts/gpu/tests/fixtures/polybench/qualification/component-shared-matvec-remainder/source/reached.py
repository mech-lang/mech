"""Count forward reads and writes in the reached six-column tail."""
from pathlib import Path
import runpy
from common import *

api = runpy.run_path(str(SCRATCH/"row-run-projection-suite/count-native.py"))
before,after=read(BASE),read(HERE/"qualified/arm/arm.json")
scope={}
reports={}
for role,arm,points,interval in (
    ("A",before,{0x6e8:"factor_load",0x6ec:"forward_load",0x704:"forward_store"},(0x6e8,0x724)),
    ("B",after,{0x66c:"factor_load",0x670:"forward_load",0x6e0:"forward_store"},(0x66c,0x724)),
):
    forms = arm["inventory"]["cases"]["bicg"]
    a = valid(forms["original"]["object"])
    b = valid(forms["decoded"]["object"])
    assert sha(a)==sha(b)
    meta = read(valid(forms["original"]["metadata"]))
    instructions=api["disassemble"](a)
    start,end=interval
    assert instructions[end]["op"]=="cbnz"
    assert instructions[end]["args"].split()[1] == f"0x{start:x}"
    body=[instructions[at] for at in range(start,end+1,4)]
    receipt=api["run_counts"](a.parent,HERE/"probes"/role,"mech_compact_closed_v2",points)
    reached={site["group"]:site["hits_per_call"] for site in receipt["sites"]}
    assert set(reached.values()) == {126 if role=="A" else 21}
    assert not any("[sp" in op["args"] for op in body)
    reports[role]={
        "object_sha256":sha(a),
        "frame_bytes":meta["stack_bytes"],
        "entry_bytes":meta["code_bytes"],
        "tail_reaches":reached,"tail_loop_instructions_per_reach":len(body),
        "executed_tail_loop_instructions":len(body)*reached["forward_load"],
        "tail_forward_transfer_bytes":2*reached["forward_load"]*(8 if role=="A" else 16),
        "stack_accesses_in_the_counted_tail_loop":0,
    }
write(HERE/"physical.json",reports)
print(json.dumps(reports,indent=2))
