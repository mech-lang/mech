"""Count exact reached arithmetic and memory operations in the reflected phase."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import re
import runpy
from common import *

native = runpy.run_path(HERE / "count-native.py")
roots = {"baseline": BASE.parent.parent, "candidate": HERE / "qualified"}
numerical = {"fmul", "fmul.2d", "fadd", "fadd.2d", "fdiv", "cmp"}
memory = {"ldr", "ldur", "ldp", "str", "stur", "stp"}

def measure(task):
    role, form = task
    folder = roots[role] / "entry/durbin" / form
    obj = folder / "entry.o"
    phase, = read(folder / "entry.metadata.json")["numeric_phases"]
    symbol = phase["symbol"]
    start = native["MACH"]["symbol"](HERE, obj, symbol)
    stops = start + phase["code_bytes"]
    sites, widths = {}, {}
    for at, data in native["disassemble"](obj).items():
        if not start <= at < stops:
            continue
        op, args = data["op"], data["args"]
        if op in numerical:
            sites[at] = op
            widths[at] = 1
        elif op in memory and re.match(r"[dq]\d+,", args):
            bank = "frame" if re.search(r"\[(sp|x29)\b", args) else "numeric"
            width = "vector" if args.startswith("q") else "scalar"
            direction = "loads" if op.startswith("ld") else "stores"
            sites[at] = f"{bank} {width} {direction}"
            widths[at] = 2 if op in {"ldp", "stp"} else 1
    output = HERE / "reach" / role / form
    trace = native["run_counts"](folder, output, symbol, sites)
    counts = Counter()
    for row in trace["sites"]:
        counts[row["group"]] += widths[row["object_offset"]] * row["hits_per_call"]
    assembly = output / "object.asm"
    assembly.write_bytes(subprocess.check_output([
        "xcrun", "llvm-objdump", "-d", "-r", "--disassemble-symbols=_" + symbol, obj,
    ]))
    print(role, form, dict(counts), flush=True)
    return (role, form, {
        "sha256": sha(obj), "counter_sha256": sha(output / "counts.json"),
        "assembly_sha256": sha(assembly), "counts": dict(counts),
        "code_bytes": phase["code_bytes"], "stack_bytes": phase["stack_bytes"],
        "output_sha256": trace["full_output_sha256"],
    })

tasks = [(role, form) for role in roots for form in ("original", "decoded")]
results = {name: {} for name in roots}
with ThreadPoolExecutor(4) as workers:
    for role, form, info in workers.map(measure, tasks):
        results[role][form] = info
for form in ("original", "decoded"):
    a, b = (results[role][form] for role in roots)
    assert a["output_sha256"] == b["output_sha256"]
    assert a["counts"]["fdiv"] == b["counts"]["fdiv"] == 39
write(HERE / "physical-work.json", results)
