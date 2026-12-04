"""Count exact reached RHS and result traffic in the qualified streamed-product Objects."""
from collections import Counter
import re
import runpy
import sys
from common import *

api = runpy.run_path(str(HERE / "count-native.py"))
subject = "mech_compact_f64_streamed_product_column"
role = sys.argv[1]
root = BASE.parent.parent / "entry" if role == "A" else HERE / "qualified/entry"
# These are instruction offsets within the emitted arithmetic symbol, checked against
# the measured disassemblies. Each replayed load supplies the RHS of every dot in its group.
rhs_offsets = {"A": (0xa4, 0x16c, 0x2b8)}
if role == "B":
    rhs_offsets["B"] = tuple(int(offset, 16) for offset in sys.argv[2:])

load_names = {"ldr", "ldur", "ldp"}
store_names = {"str", "stur", "stp"}

def v_load(inst):
    return inst["op"] in load_names and bool(re.match(r"q\d+,", inst["args"]))

def v_store(inst):
    return inst["op"] in store_names and bool(re.match(r"q\d+,", inst["args"]))

def stack_mem(inst):
    return inst["op"] in load_names | store_names and bool(re.search(r"\[(sp|x29)(,|\])", inst["args"]))

def addresses(inst):
    if not (v_load(inst) or v_store(inst)):
        return ()
    memory = inst["args"].split("[")[1].split("]")[0]
    regs, *displacement = memory.split(", #")
    displacement = int(displacement[0], 0) if displacement else 0
    width = 2 if inst["op"] in {"ldp", "stp"} else 1
    return tuple((regs, displacement + 16 * i) for i in range(width))

by_form = {}
for form in ("original", "decoded"):
    source = root / "atax" / form
    obj = source / "entry.o"
    meta = read(source / "entry.metadata.json")["automatic_matrix_storage"]["streamed_column_product"]["arithmetic"]
    start = api["MACH"]["symbol"](HERE, obj, subject)
    end = start + meta["code_bytes"]
    instructions = {pc: inst for pc, inst in api["disassemble"](obj).items() if start <= pc < end}
    sites = {}
    widths = {}
    load_segment = {}
    for pc, inst in instructions.items():
        if inst["op"] in {"b", "br", "ret", "retab", "cbz", "cbnz", "tbz", "tbnz"} or inst["op"].startswith("b."):
            load_segment.clear()
        if stack_mem(inst):
            direction = "store" if inst["op"] in store_names else "load"
            vector = inst["args"].startswith(("q", "d", "s"))
            sites[pc] = ("fp_stack_" if vector else "gpr_stack_") + direction
            widths[pc] = 2 if inst["op"] in {"ldp", "stp"} else 1
        elif v_load(inst):
            for key in addresses(inst):
                load_segment[key] = pc
        elif v_store(inst):
            keys = addresses(inst)
            sites[pc] = "output_store"
            widths[pc] = len(keys)
            for key in keys:
                prior = load_segment.pop(key, None)
                if prior is not None:
                    sites[prior] = "output_load"
                    widths[prior] = len(addresses(instructions[prior]))
        elif inst["op"] == "fmul.2d":
            is_lane = bool(re.search(r"\bv\d+\[[01]\]$", inst["args"]))
            sites[pc] = "consumer_multiply" if is_lane else "producer_multiply"
            widths[pc] = 1
    for offset in rhs_offsets[role]:
        pc = start + offset
        assert v_load(instructions[pc]) and pc not in sites, (hex(pc), instructions[pc])
        sites[pc] = "shared_input_load"
        widths[pc] = len(addresses(instructions[pc]))
    out = HERE / "probes" / role / form
    trace = api["run_counts"](source, out, subject, sites)
    reached = Counter()
    for site in trace["sites"]:
        reached[site["group"]] += site["hits_per_call"] * widths[site["object_offset"]]
    # The current unchanged MINI program is 38 by 42, so each output receives
    # exactly 38 contributions and there are 21 pairs of F64 cells in a row.
    counts = (420, 399, 420) if role == "A" else (231, 210, 231)
    expected = dict(zip(("shared_input_load", "output_load", "output_store"), counts))
    expected.update(producer_multiply=798, consumer_multiply=798)
    view = {key: reached[key] for key in expected}
    assert view == expected, {"form": form, "observed": view, "expected": expected}
    by_form[form] = {
        "reached": dict(reached),
        "arithmetic_symbol": {"offset": start, **meta},
        "object_sha256": trace["object_sha256"],
        "liveout_sha256": trace["full_output_sha256"],
        "instruction_trace_sha256": sha(out / "counts.json"),
    }
    print(role, form, dict(reached), flush=True)
assert all(by_form["original"][key] == by_form["decoded"][key]
           for key in ("reached", "arithmetic_symbol", "object_sha256", "liveout_sha256"))
write(HERE / f"{role}-producer-work.json", by_form)
