"""Count reached address and vector shuffle work in the row-schedule comparison."""
from collections import Counter
import re
import runpy
import subprocess

from common import BASE, HERE, read, sha, write

probe = runpy.run_path(HERE / "count-native.py")
SYMBOL = "mech_compact_closed_v2"
SUPPORTED = {
    "add", "sub", "mul", "madd", "mov", "mov.16b", "cmp", "orr", "ldr", "ldur",
    "ldp", "str", "stur", "stp", "ld1r.2d", "dup.2d", "fmul.2d", "fadd.2d",
    "zip1.2d", "zip2.2d", "uzp1.2d", "uzp2.2d",
}


def schedule(role, folder):
    obj = folder / "entry.o"
    prior = read(HERE / "reach" / role / "original/counts.json")
    assert prior["object_sha256"] == sha(obj)
    start = probe["MACH"]["symbol"](HERE, obj, SYMBOL)
    size = read(folder / "entry.metadata.json")["code_bytes"]
    ops = {pc: op for pc, op in probe["disassemble"](obj).items() if start <= pc < start + size}
    relocation_table = subprocess.check_output(["xcrun", "llvm-objdump", "-r", obj], text=True)
    relocated = {int(offset, 16) for offset in re.findall(r"(?m)^([0-9a-f]+) ARM64_RELOC_", relocation_table)}
    names = {pc: op["op"] for pc, op in ops.items() if pc not in relocated and op["op"] in SUPPORTED}
    out = HERE / "reached-addresses" / role
    trace = probe["run_counts"](folder, out, SYMBOL, names)
    assert trace["full_output_sha256"] == prior["full_output_sha256"]
    hits = {row["object_offset"]: row["hits_per_call"] for row in trace["sites"]}
    assert all(hits[row["object_offset"]] == row["hits_per_call"] for row in prior["sites"])
    total = Counter()
    for pc, name in names.items():
        total[name] += hits[pc]

    loops = []
    for end, branch in ops.items():
        if branch["op"] not in {"b", "cbnz", "cbz", "tbz", "tbnz"} and not branch["op"].startswith("b."):
            continue
        target = re.search(r"0x([0-9a-f]+)", branch["args"])
        if target is None:
            continue
        head = int(target[1], 16)
        if head < start or head >= end:
            continue
        inner = [pc for pc in range(head, end, 4) if pc in hits and hits[pc] > 0]
        products = [pc for pc in inner if names[pc] == "fmul.2d"]
        if not products:
            continue
        executions = hits[products[0]]
        if not all(hits[pc] == executions for pc in inner):
            continue
        counts = Counter(names[pc] for pc in inner)
        loops.append({
            "start": hex(head), "backedge": hex(end), "executions": executions,
            "static_instructions_including_backedge": (end - head) // 4 + 1,
            "counted_operations_per_iteration": dict(sorted(counts.items())),
        })
    return {"object": sha(obj), "trace": sha(out / "counts.json"),
            "reached_instructions": dict(sorted(total.items())), "inner_loops": loops}


result = {}
for role, root in (("baseline", BASE.parent.parent / "entry"), ("candidate", HERE / "qualified/entry")):
    result[role] = schedule(role, root / "mvt/original")
write(HERE / "reached-row-schedule.json", result)
for role, data in result.items():
    print(role, data["reached_instructions"], data["inner_loops"], flush=True)
