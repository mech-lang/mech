"""Recompute reached work from the saved disassembly and the unchanged suffix geometry."""
import hashlib
import json
from pathlib import Path
import re

here=Path(__file__).resolve().parent

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def instructions(path):
    return {int(text.split(maxsplit=1)[0],16):text for text in path.read_text().splitlines()}

def scan(asm, start, end, executions):
    reached=[line for address,line in asm.items() if start<=address<end]
    assert len(reached)==(end-start)//4
    stack=sum(re.search(r"\b(?:ldr|ldur)\s+q\d+, \[sp",line) is not None for line in reached)
    return {"interval":[hex(start),hex(end)],"instructions":len(reached),"executions":executions,
            "vector_stack_loads_per_execution":stack,"vector_stack_loads":stack*executions}

baseline,handover,blocked=[instructions(here/n) for n in ("initial-A-phase.asm",
    "initial-B-phase.asm","B-blocked-phase.asm")]
geometry=range(30)
old_pairs=sum(n//2 for n in geometry)
wide=sum(n//4 for n in geometry)
remainder_pairs=sum((n%4)//2 for n in geometry)
scalar=sum(n%2 for n in geometry)
assert (old_pairs,wide,remainder_pairs,scalar)==(210,98,14,15)
assert "b\t0xdec" in baseline[0x18b8]
assert "b\t0xe08" in handover[0x18f4] and "b\t0xe00" in handover[0x2304]
assert "cbnz\tx12, 0x18e0" in blocked[0x196c] and "cbnz\tx11, 0x19b4" in blocked[0x1ac0]
assert "b\t0xd58" in blocked[0x1adc]
dot=scan(blocked,0x18e0,0x1970,wide*5)
residual=scan(blocked,0x19b4,0x1ac4,wide*5)
for loop,factor_base in ((dot,"x13"),(residual,"x12")):
    start,end=map(lambda s:int(s,16),loop["interval"])
    count=sum(bool(re.search(r"\bldr\s+d\d+, \["+factor_base+r"(?:,|\])",line))
              for address,line in blocked.items() if start<=address<end)
    assert count==4
    loop.update(factor_loads=count*loop["executions"])
proof={
    "suffix_counts":{"shape":[20,30],"old_pairs":old_pairs,"wide_groups":wide,
        "remainder_pairs":remainder_pairs,"scalar_tails":scalar},
    "original":{"full_pairs":scan(baseline,0x13cc,0x18bc,old_pairs)},
    "unrolled_trial":{"full_groups":scan(handover,0x18f8,0x2308,wide),
        "remainder_pairs":scan(handover,0x13fc,0x18f8,remainder_pairs)},
    "blocked_trial":{"four_column_span":scan(blocked,0x18c0,0x1ae0,wide),
                     "dot_row_group":dot,"residual_row_group":residual},
    "method":"Executed-visit census follows the successful loop bounds. Disassembly ranges exclude scalar tails and unsuccessful exits.",
}
for name in ("initial-A-phase.asm","initial-B-phase.asm","B-blocked-phase.asm"):
    proof.setdefault("assembly_sha256",{})[name]=sha(here/name)
(here/"projection-census.json").write_text(json.dumps(proof,indent=2)+"\n")
print(json.dumps(proof["blocked_trial"]))
