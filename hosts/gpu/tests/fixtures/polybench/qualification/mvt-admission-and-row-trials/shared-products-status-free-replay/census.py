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



def admission_prefix(obj, start, ops):
    relocations = subprocess.check_output(["xcrun", "llvm-objdump", "-r", obj], text=True)
    matches = re.findall(
        r"(?m)^([0-9a-f]+)\s+ARM64_RELOC_GOT_LOAD_PAGE21\s+_mech_compact_allocate_owned_inline_f64_output_pair\s*$",
        relocations,
    )
    [limit] = [int(at, 16) for at in matches if int(at, 16) >= start]
    prefix = {pc: insn for pc, insn in ops.items() if start <= pc < limit}
    assert sorted(prefix) == list(range(start, limit, 4))
    branches = 0
    for pc, insn in prefix.items():
        name = insn["op"]
        if name.startswith("b.") or name in {"b", "cbz", "cbnz", "tbz", "tbnz"}:
            target = re.search(r"0x([0-9a-f]+)", insn["args"])
            assert target and int(target[1], 16) >= limit and name != "b", (hex(pc), insn)
            branches += 1
    count = sum(
        insn["word"] & ~0x1f in {0x52928060, 0x72a00020}
        for insn in prefix.values()
    )
    return {
        "instructions_before_allocator": len(prefix),
        "conditional_branches": branches,
        "invalid_status_materializations": count,
    }

def measure(task):
    role, form = task
    folder = roots[role] / "mvt" / form
    obj = folder / "entry.o"
    metadata = read(folder / "entry.metadata.json")
    symbol = "mech_compact_closed_v2"
    arithmetic = {"symbol": symbol, "code_bytes": metadata["code_bytes"]}
    start = probe["MACH"]["symbol"](HERE, obj, symbol)
    stop = start + arithmetic["code_bytes"]
    sites, widths = {}, {}
    ops = probe["disassemble"](obj)
    for pc, op in ops.items():
        if not start <= pc < stop:
            continue
        name, args = op["op"], op["args"]
        width = 1
        if name in {"fmul.2d", "fadd.2d", "ld1r.2d", "dup.2d", "cmp", "mul", "madd"}:
            sites[pc] = name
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
        "admission": admission_prefix(obj, start, ops),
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
        assert baseline["counts"][op] == candidate["counts"][op], (form, op)
write(HERE / "physical-work.json", work)
