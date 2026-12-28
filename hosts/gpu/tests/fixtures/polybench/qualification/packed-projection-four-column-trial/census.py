"""Verify full private-phase register traffic and ordered projection work."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import re
import runpy
import subprocess
import sys

HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parent
REPO = Path("/Users/cim310/.codex/worktrees/polybench-pr1000/mech")
flags = runpy.run_path(str(REPO / "scripts/qualify-polybench-compact-call.py"))["compact_runtime_flags"]
helper = SCRATCH / "atax-four-producer-rows/count-native.py"
sys.path.insert(0, str(helper.parent))
source = helper.read_text()
assert source.count('invoke(out,"rustc","--edition') == 1
source = source.replace('invoke(out,"rustc","--edition', 'invoke(out,"rustc",*flags(obj),"--edition')
assert source.count('"movi.2d",') == 1
source = source.replace('"movi.2d",', '"movi.2d","dup.2d","fsub.2d",')
native = {"__name__": "count_native", "__file__": str(helper), "flags":flags}
exec(compile(source, str(helper), "exec"), native)

def inspect(qual_root, form, name):
    folder = qual_root / "entry/gramschmidt" / form
    obj = folder / "entry.o"
    phase, = json.loads((folder / "entry.metadata.json").read_text())["numeric_phases"]
    symbol = phase["symbol"]
    asm = subprocess.check_output(["xcrun", "llvm-objdump", "-d", "-r", obj], text=True)
    start = int(re.search(rf"(?m)^([0-9a-f]+) <_{symbol}>:$", asm)[1], 16)
    end = start + phase["code_bytes"]
    sites = {}
    for at, word in native["disassemble"](obj).items():
        if not start <= at < end:
            continue
        op, args = word["op"], word["args"]
        if op == "fmul.2d":
            sites[at] = ("lane FMUL" if "[" in args else "ordinary SIMD FMUL")
        elif op in ("fadd.2d", "fsub.2d"):
            sites[at] = op
        elif op in ("fdiv", "fdiv.2d", "dup.2d"):
            sites[at] = op
        elif op in ("ldr", "ldur", "ldp", "str", "stur", "stp") and "[sp" in args:
            if re.match(r"q\d+,", args):
                sites[at] = "SIMD frame load" if op.startswith("ld") else "SIMD frame store"
            elif re.match(r"d\d+,", args):
                sites[at] = "scalar FP frame"
    out = HERE / "reach" / name / form
    if (out / "counts.json").is_file():
        result = json.loads((out / "counts.json").read_bytes())
        assert result["object_sha256"] == native["sha"](obj)
        assert {row["object_offset"]: row["group"] for row in result["sites"]} == sites
    else:
        result = native["run_counts"](folder, out, symbol, sites)
        (out / "object.asm").write_text(asm)
    totals = Counter()
    for row in result["sites"]:
        totals[row["group"]] += row["hits_per_call"]
    return {"name":name,"form":form,"Object_sha256":result["object_sha256"],
            "counts":dict(totals),"code_bytes":phase["code_bytes"],"stack_bytes":phase["stack_bytes"],
            "assembly_sha256":hashlib.sha256(asm.encode()).hexdigest(),
            "counter_sha256":native["sha"](out / "counts.json")}

roots = {"baseline": SCRATCH/"grouped-projection-isolated/qualified", "wide": HERE/"qualified",
         "scheduled": HERE/"placement-qualified"}
jobs = [(q,form,name) for name,q in roots.items() if q.is_dir() for form in ("original","decoded")]
with ThreadPoolExecutor(3) as pool:
    records = list(pool.map(lambda args: inspect(*args), jobs))
for record in records:
    print(record)
(HERE / "physical-work.json").write_text(json.dumps(records, indent=2) + "\n")
