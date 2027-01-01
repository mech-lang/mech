"""Check the exact hot entry, replay boundary and dynamic descriptor traffic."""
import collections
import re
from runpy import run_path
from common import *

probe = run_path(str(SCRATCH / "retained-projection-pair/count-native.py"))
roots = {"A": BASE.parent.parent / "entry", "B": HERE / "candidate/entry"}
symbol = "mech_compact_closed_v2"
reports = {}
for label, root in roots.items():
    for form in ("original", "decoded"):
        case = root / "gramschmidt" / form
        obj = case / "entry.o"
        metadata = read(case / "entry.metadata.json")
        instructions = probe["disassemble"](obj)
        first = probe["MACH"]["symbol"](HERE, obj, symbol)
        last = first + metadata["code_bytes"]
        listing = subprocess.check_output(["xcrun", "llvm-objdump", "-d", "-r", obj], text=True)
        def relocations(name):
            return [at for match in re.finditer(fr"(?m)^\s*([0-9a-f]+):\s+ARM64_RELOC_\S+\s+_{name}\s*$", listing)
                    if first <= (at := int(match[1],16)) < last]
        group = relocations("mech_compact_allocate_inline_f64_output_group")
        assert group
        allocation = next(pc for pc in range(group[0], group[0]+32, 4)
                          if instructions[pc]["op"]=="blr")
        numerical = relocations("mech_compact_numeric_5")
        assert len(numerical) == 1
        mode_queries = relocations("mech_compact_requires_source_allocations")
        assert bool(mode_queries) == (label == "A")
        assert bool(relocations("mech_compact_shadow_replay")) == (label == "B")
        sites = {}
        for pc, ins in instructions.items():
            if not first <= pc < numerical[0]:
                continue
            op, args = ins["op"], ins["args"]
            if op not in {"ldr", "ldur", "ldp", "str", "stur", "stp"}:
                continue
            # Callee-save stores are part of the frame measurement below.
            if re.search(r"\[sp, #[^]]+\]$", args):
                where = "admission" if pc < allocation else "seed and phase packet"
                kind = "loads" if op.startswith("l") else "stores"
                sites[pc] = f"{where} stack {kind}"
        out = HERE / "census" / label / form
        trace = probe["run_counts"](case, out, symbol, sites)
        counts = collections.Counter()
        for record in trace["sites"]:
            counts[record["group"]] += record["hits_per_call"]
        reports[f"{label}/{form}"] = {
            "Object_sha256": sha(obj), "stack_bytes": metadata["stack_bytes"],
            "code_bytes": metadata["code_bytes"], "stage_stack_instructions": dict(counts),
            "mode_check_in_group_only": not mode_queries,
            "checked_replay": metadata.get("shadow_entry", {}).get("checked_replay"),
            "output_sha256": trace["full_output_sha256"], "trace_sha256": sha(out / "counts.json"),
        }
        print(label, form, metadata["stack_bytes"], dict(counts), flush=True)
assert len({row["output_sha256"] for row in reports.values()}) == 1
for form in ("original", "decoded"):
    before, after = (reports[f"{arm}/{form}"] for arm in "AB")
    assert after["stack_bytes"] * 20 < before["stack_bytes"], (before, after)
    for metric in ("admission stack loads", "admission stack stores"):
        assert after["stage_stack_instructions"].get(metric, 0) < before["stage_stack_instructions"][metric]
write(HERE / "physical-work.json", reports)
