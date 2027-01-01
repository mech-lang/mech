"""Confirm the cache hints in the exact qualified Object and their reached counts."""
from collections import Counter
import re
from runpy import run_path
from common import *

native = run_path(str(HERE / "count-native.py"))
roots = {"A": BASE.parent.parent / "entry", "B": HERE / "candidate/entry"}
symbol = "mech_compact_closed_v2"
results = {}
for role, root in roots.items():
    for form in ("original", "decoded"):
        case = root / "gramschmidt" / form
        obj = case / "entry.o"
        detail = read(case / "entry.metadata.json")["shadow_entry"]["ordinary_entry"]
        start = native["MACH"]["symbol"](HERE, obj, symbol)
        stop = start + detail["code_bytes"]
        insns = native["disassemble"](obj)
        hints = {}
        for pc, inst in insns.items():
            if start <= pc < stop and inst["op"] == "prfm":
                hint = inst["args"].split(",", 1)[0]
                assert hint in ("pldl1keep", "pstl1keep"), inst
                hints[pc] = hint
        listing = subprocess.check_output(["xcrun", "llvm-objdump", "-r", "-d",
            "--disassemble-symbols=_" + symbol, obj], text=True)
        (HERE / f"{role}-{form}-entry.asm").write_text(listing)
        match, = re.findall(
            r"(?m)^\s*([a-f0-9]+):\s+ARM64_RELOC_GOT_LOAD_PAGE21\s+_mech_compact_allocate_inline_f64_output_group",
            "\n".join(line for line in listing.splitlines()
                      if (site := re.match(r"\s*([a-f0-9]+):", line)) and
                      start <= int(site[1], 16) < stop),
        )
        allocator = int(match, 16)
        call = next(pc for pc in range(allocator, stop, 4) if insns[pc]["op"] == "blr")
        counts = Counter()
        reach = None
        if role == "A":
            assert not hints
        else:
            assert len(hints) == 32
            assert all((pc < allocator) == (kind == "pldl1keep") for pc, kind in hints.items())
            assert all(pc > call for pc, kind in hints.items() if kind == "pstl1keep")
            out = HERE / "census" / role / form
            trace = native["run_counts"](case, out, symbol, hints)
            assert all(site["hits_per_call"] == 1 for site in trace["sites"])
            counts.update(site["group"] for site in trace["sites"])
            assert counts == {"pldl1keep": 16, "pstl1keep": 16}
            reach = sha(out / "counts.json")
        results[role + "/" + form] = {
            "object_sha256": sha(obj),
            "full_output_sha256": sha(case / "call.stdout"),
            "entry_code_bytes": detail["code_bytes"],
            "root_stack_bytes": detail["stack_bytes"],
            "inline_group_call_pc": hex(call),
            "hints_reached": dict(counts),
            "hints": {hex(pc): insns[pc]["args"] for pc in hints},
            "reachability_trace_sha256": reach,
        }
        print(role, form, dict(counts), flush=True)
assert len({r["full_output_sha256"] for r in results.values()}) == 1
write(HERE / "physical-work.json", results)
