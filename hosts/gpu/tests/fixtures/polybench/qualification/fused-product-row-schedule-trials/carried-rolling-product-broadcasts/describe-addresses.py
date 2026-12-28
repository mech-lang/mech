"""Check the reached combined loads and the immediately preceding address adds."""
from common import *
import re

summary={}
for name,source in (
    ("previous","materialized-rolling-product-broadcasts"),
    ("carried","carried-rolling-product-broadcasts"),
):
    target=SCRATCH/source/"reach/B/original"
    math=(target/"arithmetic.asm").read_text()
    ops={int(m[1],16):(m[2],m[3].strip()) for m in re.finditer(
        r"(?m)^\s*([0-9a-f]+):\s+[0-9a-f]{8}\s+(\S+)([^\n]*)",math)}
    matching=[]
    for site in read(target/"counts.json")["sites"]:
        if site["group"]!="ld1r.2d" or not site["hits_per_call"]:
            continue
        at=site["object_offset"]
        address=re.search(r"\[(x\d+)\]",site["args"])[1]
        op,args=ops[at-4]
        matching.append({
            "pc":hex(at),"load":site["args"],"prior_mnemonic":op,"prior_operands":args,
            "visits":site["hits_per_call"],
            "requires_previous_add":op=="add" and args.startswith(address+","),
        })
    assert sum(r["visits"] for r in matching)==640
    summary[name]=matching
write(HERE/"coefficient-addresses.json",summary)
for role,reads in summary.items():
    print(role,sum(r["visits"] for r in reads if r["requires_previous_add"]),flush=True)
