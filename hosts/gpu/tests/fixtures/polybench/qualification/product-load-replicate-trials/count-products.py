"""Count executed reduction-block instructions and physical SIMD work."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import re
import runpy
import subprocess
import sys

HERE = Path(__file__).resolve().parent
BASE = HERE.parent / "grouped-projection-isolated/qualified/entry"
REPLAY = HERE.parent / "atax-four-producer-rows/count-native.py"
sys.path.insert(0, str(REPLAY.parent))
replay = REPLAY.read_text()
assert replay.count('"movi.2d",') == 1
replay = replay.replace('"movi.2d",', '"movi.2d","dup.2d",')
native = {"__name__": "count_native", "__file__": str(REPLAY)}
exec(compile(replay, str(REPLAY), "exec"), native)

def product_counts(case, form, variant):
    if variant == "plain":
        folder = BASE / case / form
    else:
        folder = HERE / ("qualified-" + variant) / "entry" / case / form
    math = json.loads((folder / "entry.metadata.json").read_text())["automatic_matrix_storage"]["arithmetic"]
    obj = folder / "entry.o"
    symbol = math["symbol"]
    disassembly = subprocess.check_output(["xcrun", "llvm-objdump", "-d", obj], text=True)
    start = int(re.search(rf"(?m)^([0-9a-f]+) <_{symbol}>:$", disassembly)[1], 16)
    end = start + math["code_bytes"]
    instructions = native["disassemble"](obj)
    categories = {key:key for key in ("fmul.2d", "fadd.2d", "ld1r.2d", "dup.2d")}
    split = {start, end}
    for at in range(start, end, 4):
        ins = instructions[at]
        if ins["op"] == "b" or ins["op"].startswith(("b.", "cb", "tb")):
            split.add(at + 4)
            target = re.search(r"0x([0-9a-f]+) <", ins["args"])
            if target and start <= int(target[1], 16) < end:
                split.add(int(target[1], 16))
    blocks = {}
    for first, last in zip(sorted(split), sorted(split)[1:]):
        body = [(at, instructions[at]) for at in range(first, last, 4)]
        products = [at for at, ins in body if ins["op"] == "fmul.2d"]
        if not products or sum(ins["op"] == "fadd.2d" for _, ins in body) != len(products):
            continue
        target = re.search(r"0x([0-9a-f]+) <", body[-1][1]["args"])
        if target and int(target[1], 16) <= first:
            blocks[products[0]] = {"instructions":len(body),"products":len(products)}
    sites = {}
    for at in range(start, end, 4):
        ins = instructions[at]
        if ins["op"] in categories:
            sites[at] = categories[ins["op"]]
        if (ins["op"] in ("ldr", "ldur", "str", "stur", "ldp", "stp")
                and re.match(r"[dq]\d+,", ins["args"]) and "[sp" in ins["args"]):
            sites[at] = "SIMD frame accesses"
    out = HERE / "counts" / case / form / variant
    receipt = native["run_counts"](folder, out, symbol, sites)
    packed_work = Counter()
    reached_blocks = Counter()
    for row in receipt["sites"]:
        hits = row["hits_per_call"]
        packed_work[row["group"]] += hits
        if row["object_offset"] in blocks:
            rec = blocks[row["object_offset"]]
            reached_blocks["loop instructions"] += hits * rec["instructions"]
            reached_blocks["loop products"] += hits * rec["products"]
            reached_blocks[f'{rec["products"]} packed products per loop'] += hits
    return {"case":case, "form":form, "variant":variant, "full_kernel":dict(packed_work),
            "reduction_loops":dict(reached_blocks), "arithmetic":math,
            "object_sha256":receipt["object_sha256"], "word_trace_sha256":native["sha"](out / "counts.json")}

jobs = [(case, form, variant)
        for case,variants in (("2mm", ("plain", "plain-ordered", "retained-ordered")),
                              ("3mm", ("plain", "retained")))
        for form in ("original", "decoded") for variant in variants]
with ThreadPoolExecutor(4) as pool:
    result = list(pool.map(lambda args: product_counts(*args), jobs))
for record in result:
    print(record["case"], record["form"], record["variant"], record["full_kernel"], record["reduction_loops"])
(HERE / "physical-work.json").write_text(json.dumps(result, indent=2) + "\n")
