"""Count numerical loads and operations in the exact scored private phase."""
import re
import runpy
from concurrent.futures import ThreadPoolExecutor
from common import *

probe = runpy.run_path(str(HERE / "count-native.py"))
roots = {"A": BASE.parent.parent / "entry", "B": HERE / "qualified" / "entry"}
forms = ("original", "decoded")


def inspect(job):
    role, form = job
    source = roots[role] / "gramschmidt" / form
    obj = source / "entry.o"
    phase, = read(source / "entry.metadata.json")["numeric_phases"]
    assert phase["projection_seed"]["validates_residual"]
    symbol = phase["symbol"]
    start = probe["MACH"]["symbol"](HERE, obj, symbol)
    end = start + phase["code_bytes"]
    ops = probe["disassemble"](obj)
    selected = {}
    for pc, inst in ops.items():
        if not start <= pc < end:
            continue
        op, args = inst["op"], inst["args"]
        if op in {"ldp", "ldr", "ldur", "stp", "str", "stur"} and re.match("[dq]\\d+,", args) and "[" in args:
            bank = "stack" if "[sp" in args else "bank"
            width = "scalar" if args.startswith("d") else "vector"
            action = "loads" if op.startswith("l") else "stores"
            selected[pc] = f"{bank} {width} {action}"
        elif op in {"add", "lsl", "lsr", "asr", "madd", "msub", "mul", "sub", "cmp"} and args.startswith(("x", "w")):
            selected[pc] = "integer " + op
        elif op in {"and.16b", "cmeq.2d", "orr.16b", "umaxp.4s", "fcmp"}:
            selected[pc] = "validation " + op
        elif op in {"fmul", "fmul.2d", "fmul.d", "fmul.s", "fadd", "fadd.2d", "fdiv", "fdiv.2d", "fsub", "fsub.2d", "fsqrt"}:
            selected[pc] = op
    out = HERE / "reach" / role / form
    trace = probe["run_counts"](source, out, symbol, selected)
    asm = subprocess.check_output(["xcrun", "llvm-objdump", "-d", "--disassemble-symbols=_" + symbol, obj])
    (out / "phase.asm").write_bytes(asm)
    counts = {}
    unaligned = {}
    bank_pairs = {"ldp": 0, "stp": 0}
    for site in trace["sites"]:
        op, group = site["op"], site["group"]
        if group.startswith("bank vector") and op in bank_pairs:
            bank_pairs[op] += site["hits_per_call"]
        unaligned[group] = unaligned.get(group,0) + site["unaligned_per_call"]
        counts[group] = counts.get(group, 0) + site["hits_per_call"] * (2 if op in {"ldp", "stp"} else 1)
    result = {
        "object_sha256": sha(obj),
        "trace_sha256": sha(out / "counts.json"),
        "liveout_sha256": trace["full_output_sha256"],
        "counts": counts,
        "unaligned": {k:v for k,v in unaligned.items() if k.startswith("bank vector")},
        "vector_pairs": bank_pairs,
        "vector_bank_transfer_instructions": sum(counts[n] for n in ("bank vector loads", "bank vector stores")) - sum(bank_pairs.values()),
        "code_bytes": phase["code_bytes"],
        "stack_bytes": phase["stack_bytes"],
    }
    print(role, form, result, flush=True)
    return result


results = {role: {} for role in roots}
jobs = [(role, form) for role in roots for form in forms]
with ThreadPoolExecutor(max_workers=2) as pool:
    for (role, form), result in zip(jobs, pool.map(inspect, jobs)):
        results[role][form] = result
assert len({result["liveout_sha256"] for group in results.values() for result in group.values()}) == 1
write(HERE / "physical-work.json", results)

for form in forms:
    a, b = (results[role][form]["counts"] for role in ("A", "B"))
    for name, count in a.items():
        if name.startswith(("f", "bank ")) and name != "bank scalar loads":
            assert b.get(name) == count, (form, name, count, b.get(name))
    assert a["bank scalar loads"] - b["bank scalar loads"] == 600, (form, a, b)
