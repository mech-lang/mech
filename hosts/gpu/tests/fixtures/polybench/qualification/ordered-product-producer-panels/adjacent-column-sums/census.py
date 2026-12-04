"""Count the reached numerical work of the stock and register-resident schedules."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import re
import runpy
from common import BASE, HERE, read, sha, subprocess, write

probe = runpy.run_path(HERE / "count-native.py")
roots = {"A": BASE.parent.parent / "entry", "B": HERE / "qualified/entry"}
operations = {"fmul.2d", "fadd.2d", "ld1r.2d", "dup.2d", "cmp", "mul", "madd",
              "zip1.2d", "zip2.2d", "uzp1.2d", "uzp2.2d", "mov.16b"}
loads = {"ldr", "ldur", "ldp"}
stores = {"str", "stur", "stp"}

def measure(task):
    role, form = task
    folder = roots[role] / "2mm" / form
    obj = folder / "entry.o"
    storage = read(folder / "entry.metadata.json")["automatic_matrix_storage"]
    math = storage["arithmetic"] if role == "A" else storage["register_product_chain"]["arithmetic"]
    name = math["symbol"]
    assert name == ("mech_compact_f64_products" if role == "A" else "mech_compact_f64_products_register_rows")
    start = probe["MACH"]["symbol"](HERE, obj, name)
    stop = start + math["code_bytes"]
    sites = {}
    widths = {}
    for pc, instruction in probe["disassemble"](obj).items():
        if not start <= pc < stop:
            continue
        op, args = instruction["op"], instruction["args"]
        if op in operations:
            sites[pc] = "fmul by element" if op == "fmul.2d" and "[" in args else op
            widths[pc] = 1
        elif op in loads | stores and re.match(r"[dq]\d+,", args):
            astack = re.search(r"\[(?:sp|x29)\b", args) is not None
            bank = "frame" if astack else "data"
            action = "loads" if op in loads else "stores"
            sites[pc] = f"{bank} {action}"
            widths[pc] = 2 if op in {"ldp", "stp"} else 1
    output = HERE / "reach" / role / form
    saved = output / "counts.json"
    if saved.is_file():
        receipt = read(saved)
        assert receipt["object_sha256"] == sha(obj)
        assert {site["object_offset"]:site["group"] for site in receipt["sites"]} == sites
    else:
        receipt = probe["run_counts"](folder, output, name, sites)
    reached = Counter()
    for site in receipt["sites"]:
        hits = site["hits_per_call"]
        amount = hits * widths[site["object_offset"]]
        reached[site["group"]] += amount
        if site["group"].startswith("frame ") and hits > 1:
            reached["repeated " + site["group"]] += amount
    (output / "object.asm").write_bytes(subprocess.check_output([
        "xcrun", "llvm-objdump", "-d", "-r", "--disassemble-symbols=_" + name, obj,
    ]))
    print(role, form, dict(reached), flush=True)
    return {"object_sha256": sha(obj), "trace_sha256": sha(saved),
            "output_sha256": receipt["full_output_sha256"], "arithmetic": math,
            "reached": dict(reached)}

tasks = [(role, form) for role in "AB" for form in ("original", "decoded")]
with ThreadPoolExecutor(4) as pool:
    arms = dict(zip((f"{role}-{form}" for role,form in tasks), pool.map(measure,tasks)))
for form in ("original", "decoded"):
    a,b = (arms[f"{role}-{form}"] for role in "AB")
    assert a["output_sha256"] == b["output_sha256"]
    expected = [a["reached"]["fmul.2d"], a["reached"]["fadd.2d"]]
    actual = [b["reached"].get("fmul.2d",0) + b["reached"].get("fmul by element",0), b["reached"]["fadd.2d"]]
    assert expected == actual, (form,expected,actual)
write(HERE / "physical-work.json", arms)
