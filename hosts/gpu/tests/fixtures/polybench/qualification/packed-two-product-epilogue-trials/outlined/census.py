"""Trace executed ordered product arithmetic and its memory instructions."""

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import re
import runpy
from common import *

probe = runpy.run_path(HERE / "count-native.py")
roots = {"baseline": BASE.parent.parent / "entry", "candidate": HERE / "qualified/entry"}
parser = argparse.ArgumentParser()
parser.add_argument("--reference", type=Path)
args = parser.parse_args()
if args.reference:
    roots["indexed"] = args.reference.resolve()



def measure(task):
    role, form = task
    folder = roots[role] / "2mm" / form
    obj = folder / "entry.o"
    storage = read(folder / "entry.metadata.json")["automatic_matrix_storage"]
    arithmetic = (storage["arithmetic"] if role == "baseline" else
                  storage["packed_row_chain"]["arithmetic"])
    symbol = arithmetic["symbol"]
    start = probe["MACH"]["symbol"](HERE, obj, symbol)
    stop = start + arithmetic["code_bytes"]
    sites, widths = {}, {}
    for pc, op in probe["disassemble"](obj).items():
        if not start <= pc < stop:
            continue
        name, args = op["op"], op["args"]
        width = 1
        if name in {"fmul.2d", "fadd.2d", "ld1r.2d", "dup.2d", "cmp", "mul", "madd"}:
            sites[pc] = name
            if name == "fmul.2d" and re.search(r"v\d+\[[01]\]$", args):
                sites[pc] = "fmul.2d lane"
        elif name in {"ldr", "ldur", "ldp", "str", "stur", "stp"}:
            stack = bool(re.search(r'\[(sp|x29)(,|\])', args))
            if not args.startswith(("q", "d")) and not stack:
                continue
            operation = "stores" if name.startswith("st") else "loads"
            group = "stack" if stack else "data"
            lane = {"q": "packed", "d": "scalar"}.get(args[0], "integer")
            sites[pc] = f"{group}_{lane}_{operation}"
            width = 2 if name in {"ldp", "stp"} else 1
        else:
            continue
        widths[pc] = width
    directory = HERE / "reach" / role / form
    saved = directory / "counts.json"
    if saved.is_file():
        receipt = read(saved)
        assert receipt["object_sha256"] == sha(obj)
        assert {site["object_offset"]: site["group"] for site in receipt["sites"]} == sites
    else:
        receipt = probe["run_counts"](folder, directory, symbol, sites)
    counts = Counter()
    for site in receipt["sites"]:
        counts[site["group"]] += widths[site["object_offset"]] * site["hits_per_call"]
    (directory / "arithmetic.asm").write_bytes(subprocess.check_output([
        "xcrun", "llvm-objdump", "-d", "--disassemble-symbols=_" + symbol, obj,
    ]))
    print(role, form, dict(counts), flush=True)
    return {
        "object_sha256": sha(obj), "arithmetic": arithmetic, "counts": dict(counts),
        "full_output_sha256": receipt["full_output_sha256"],
        "trace_sha256": sha(directory / "counts.json"),
    }


tasks = [(role, form) for role in roots for form in ("original", "decoded")]
work = {role: {} for role in roots}
with ThreadPoolExecutor(max_workers=2) as pool:
    for (role, form), report in zip(tasks, pool.map(measure, tasks)):
        work[role][form] = report
for form in ("original", "decoded"):
    baseline, candidate = (work[role][form] for role in ("baseline", "candidate"))
    assert baseline["full_output_sha256"] == candidate["full_output_sha256"]
    for op in ("fmul.2d", "fadd.2d"):
        total = lambda row: row["counts"].get(op,0) + row["counts"].get(op+" lane",0)
        assert total(baseline) == total(candidate), (form, op, total(baseline), total(candidate))
write(HERE / "physical-work.json", work)
