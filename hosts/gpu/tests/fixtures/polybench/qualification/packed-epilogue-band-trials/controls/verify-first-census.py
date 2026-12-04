"""Count reached packed numerical tiles and the sole remaining conversion loop."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import re
import subprocess
import sys
from common import *

REPLAY = SCRATCH / "atax-four-producer-rows/count-native.py"
sys.path.insert(0, str(REPLAY.parent))
body = REPLAY.read_text().replace('"movi.2d",', '"movi.2d","dup.2d","zip1.2d","zip2.2d",')
native = {"__name__": "count_native", "__file__": str(REPLAY)}
exec(compile(body, str(REPLAY), "exec"), native)

def counts(arm, form):
    root = (BASE.parent.parent if arm=="baseline" else HERE.parent/"qualified")
    folder = root / "entry/2mm" / form
    obj = folder / "entry.o"
    storage = read(folder/"entry.metadata.json")["automatic_matrix_storage"]
    math = storage["arithmetic"] if arm=="baseline" else storage["packed_intermediate"]["arithmetic"]
    symbol = math["symbol"]
    asm = subprocess.check_output(["xcrun","llvm-objdump","-d","-r",obj], text=True)
    start = int(re.search(rf"(?m)^([0-9a-f]+) <_{symbol}>:$", asm)[1], 16)
    end = start + math["code_bytes"]
    instructions = native["disassemble"](obj)
    split = {start, end}
    for at in range(start, end, 4):
        ins = instructions[at]
        if ins["op"] == "b" or ins["op"].startswith(("b.", "cb", "tb")):
            split.add(at + 4)
            target = re.search(r"0x([0-9a-f]+) <", ins["args"])
            if target and start <= int(target[1], 16) < end:
                split.add(int(target[1], 16))
    blocks = {}
    sites = {}
    for at in range(start, end, 4):
        ins = instructions[at]
        if ins["op"] in {"fmul.2d", "fadd.2d", "ld1r.2d", "dup.2d"}:
            kind = "fmul by element" if ins["op"] == "fmul.2d" and "[" in ins["args"] else ins["op"]
            sites[at] = kind
        elif (ins["op"] in ("ldr", "ldur", "str", "stur", "ldp", "stp")
              and re.match(r"[dq]\d+,", ins["args"]) and "[sp" in ins["args"]):
            sites[at] = "FP frame accesses"
    for first, last in zip(sorted(split), sorted(split)[1:]):
        code = [(at, instructions[at]) for at in range(first, last, 4)]
        target = re.search(r"0x([0-9a-f]+) <", code[-1][1]["args"])
        if not target or int(target[1],16) > first:
            continue
        products = [at for at, ins in code if ins["op"] == "fmul.2d"]
        if products and sum(ins["op"] == "fadd.2d" for _, ins in code) == len(products):
            reduction = any(ins["op"] == "ld1r.2d" or
                            (ins["op"] == "fmul.2d" and "[" in ins["args"])
                            for _, ins in code)
            category = "reduction" if reduction else "epilogue"
            blocks[products[0]] = {f"{category} body instructions": len(code),
                                    f"{category} products": len(products)}
        shuffle = next((at for at,op in code if op["op"] in ("zip1.2d","uzp1.2d")), None)
        if shuffle and not products:
            def vectors(operations):
                return sum(2 if ins["op"].endswith("p") else 1
                           for _, ins in code if ins["op"] in operations and ins["args"].startswith("q"))
            loads = vectors(("ldr","ldur","ldp"))
            stores = vectors(("str","stur","stp"))
            # Final layout stores can shuffle live results without loading
            # a source band. Only the four-load/four-store span packs input.
            if loads == stores == 4:
                blocks[shuffle] = {"packing vector loads":loads, "packing vector stores":stores,
                                   "packing instructions":len(code)}
                sites[shuffle] = "packing loop visits"
    out = HERE.parent/"reach"/arm/form
    if (out/"counts.json").is_file():
        receipt = read(out/"counts.json")
        assert receipt["object_sha256"] == sha(obj)
        captured = {row["object_offset"]:row["group"] for row in receipt["sites"]}
        assert all(captured[at] == group for at, group in sites.items())
    else:
        receipt = native["run_counts"](folder,out,symbol,sites)
        (out/"object.asm").write_text(asm)
    totals = Counter()
    for site in receipt["sites"]:
        if site["object_offset"] not in sites:
            continue
        hits = site["hits_per_call"]
        totals[site["group"]] += hits
        for quantity, count in blocks.get(site["object_offset"],{}).items():
            totals[quantity] += hits * count
    return {"arm":arm, "form":form, "object_sha256":sha(obj), "arithmetic":math,
            "counter_sha256":sha(out/"counts.json"), "reached":dict(totals)}

with ThreadPoolExecutor(4) as pool:
    records = dict(zip(("A-original","A-decoded","B-original","B-decoded"),
              pool.map(lambda args: counts(*args), ((a,p) for a in ("baseline","packed")
                                                       for p in ("original","decoded")))))
for form in ("original","decoded"):
    a,b = (records[x+"-"+form]["reached"] for x in "AB")
    assert a["fmul.2d"] == b["fmul.2d"] + b["fmul by element"]
    assert a["fadd.2d"] == b["fadd.2d"]
    assert a["reduction products"] == b["reduction products"] == 6624
    assert b["packing vector loads"] == b["packing vector stores"] == 176
    assert b["reduction body instructions"] < a["reduction body instructions"]
    print(form,a,b)
write(HERE.parent/"physical-work-verified.json", records)
