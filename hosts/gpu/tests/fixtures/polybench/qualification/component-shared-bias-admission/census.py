"""Count the reached arithmetic and checks before reserving result ownership."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import re
import runpy
from common import *

probe = runpy.run_path(HERE/"count-native.py")
roots = {"baseline": BASE.parent.parent/"entry", "candidate": HERE/"qualified/entry"}
groups = {"mul":"dimension multiplies", "umulh":"dimension overflow multiplies", "cmp":"comparisons"}

def count(task):
    role, program, form = task
    folder = roots[role]/program/form
    obj = folder/"entry.o"
    symbol = "mech_compact_closed_v2"
    start = probe["MACH"]["symbol"](HERE, obj, symbol)
    asm = subprocess.check_output(["xcrun","llvm-objdump","-d","-r","--disassemble-symbols=_"+symbol,obj],text=True)
    cutoff = re.search(
        r"(?m)^\s*([a-f0-9]+):\s+ARM64_RELOC_GOT_LOAD_PAGE21\s+_mech_compact_allocate_owned_inline_f64_output_pair",asm,
    )
    assert cutoff and int(cutoff[1],16)>start
    end = int(cutoff[1],16)
    sites = {
        pc:groups[inst["op"]]
        for pc,inst in probe["disassemble"](obj).items()
        if start <= pc < end and inst["op"] in groups
    }
    evidence = HERE/"reach"/role/program/form
    result = probe["run_counts"](folder,evidence,symbol,sites)
    (evidence/"entry.asm").write_text(asm)
    counts = Counter()
    for site in result["sites"]:
        counts[site["group"]] += site["hits_per_call"]
    print(role,program,form,dict(counts),end-start,flush=True)
    return {"object":result["object_sha256"],"stdout":result["full_output_sha256"],
            "entry_to_reservation_bytes":end-start,"counts":dict(counts),"trace":sha(evidence/"counts.json")}

tests=[(role,program,form) for role in roots for program in ("bicg","mvt") for form in ("original","decoded")]
with ThreadPoolExecutor(max_workers=2) as pool:
    work = dict(zip(tests,pool.map(count,tests)))
for _,program,form in tests:
    a,b = (work[role,program,form] for role in roots)
    assert a["stdout"] == b["stdout"]
write(HERE/"physical-work.json",{"/".join(key):value for key,value in work.items()})
