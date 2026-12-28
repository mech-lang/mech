"""Count actual ARM64 numerical accesses and arithmetic across one 2mm call."""
import re
import runpy
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from common import *

native = runpy.run_path(str(HERE / "count-native.py"))
roots = {"A": BASE.parent.parent / "entry", "B": HERE / "qualified" / "entry"}


def measure(role, form):
    folder = roots[role] / "2mm" / form
    obj = folder / "entry.o"
    math = read(folder / "entry.metadata.json")["automatic_matrix_storage"]["arithmetic"]
    symbol = math["symbol"]
    start = native["MACH"]["symbol"](HERE, obj, symbol)
    end = start + math["code_bytes"]
    ops = native["disassemble"](obj)
    sites = {}
    for pc, inst in ops.items():
        if not start <= pc < end:
            continue
        op, args = inst["op"], inst["args"]
        if op in {"mov.16b", "mov", "fmov"}:
            sites[pc] = op
    out = HERE / "reach-moves" / role / form
    trace = native["run_counts"](folder, out, symbol, sites)
    (out / "arithmetic.asm").write_bytes(subprocess.check_output(
        ["xcrun", "llvm-objdump", "-d", "--disassemble-symbols=_" + symbol, obj]))
    counts = Counter()
    for site in trace["sites"]:
        hits = site["hits_per_call"]
        if site["op"] in {"ldp", "stp"}:
            hits *= 2
        counts[site["group"]] += hits
    result = {
        "object_sha256": sha(obj), "arithmetic": math, "counts_sha256": sha(out / "counts.json"),
        "liveout_sha256": trace["full_output_sha256"], "counts": dict(counts),
    }
    print(role, form, result, flush=True)
    return result


cases = [(role, form) for role in roots for form in ("original", "decoded")]
with ThreadPoolExecutor(max_workers=2) as pool:
    results = list(pool.map(lambda values: measure(*values), cases))
assert len({row["liveout_sha256"] for row in results}) == 1
work = {role: {} for role in roots}
for (role, form), row in zip(cases, results, strict=True):
    work[role][form] = row
for form in ():
    a,b = [work[role][form]["counts"] for role in "AB"]
    assert a["fadd.2d"] == b["fadd.2d"]
    assert a["fmul.2d"] + a.get("fmul by element", 0) == b["fmul.2d"] + b.get("fmul by element", 0)
write(HERE / "physical-moves.json", work)
