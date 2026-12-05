"""Count return-path memory and reference work in the actual native Objects."""
import collections
import re
from runpy import run_path
from common import *

probe = run_path(str(SCRATCH / "retained-projection-pair/count-native.py"))
locations = {
    "A": (BASE.parent.parent/"entry", ((0x13D0, 0x15E0), (0xA160, 0xA39C)), "x2", ()),
    "B": (HERE/"candidate/entry", ((0x1364, 0x13E4),), "x0", (0x136C, 0x1398, 0x13BC)),
}
results = {}
yes = {"ldr", "ldur", "ldp", "str", "stur", "stp"}
for label, (entry, ranges, output, owner_sets) in locations.items():
    for form in ("original", "decoded"):
        case = entry/"gramschmidt"/form
        obj = case/"entry.o"
        instructions = probe["disassemble"](obj)
        selected = {}
        output_words = set()
        for address, ins in instructions.items():
            if not any(first <= address < end for first, end in ranges):
                continue
            op, args = ins["op"], ins["args"]
            if op in yes and "[sp," in args:
                selected[address] = "stack loads" if op.startswith("l") else "stack stores"
            elif address in owner_sets:
                assert op == "str" and re.match(r"x3, \[x1(?:, #(?:48|96))?\]$", args)
                selected[address] = "set fresh count"
            elif op in ("add", "sub") and re.match(r"x(\d+), x\1, #1$", args):
                selected[address] = "reference increments" if op == "add" else "reference decrements"
            elif op == "str" and (label == "B" or address >= 0xA310):
                match = re.fullmatch(fr"x\d+, \[{output}(?:, #(\d+))?\]", args)
                if match:
                    selected[address] = "result packet stores"
                    output_words.add(int(match[1] or "0") // 8)
        assert output_words == set(range(18)), (label, form, output_words)
        trace = probe["run_counts"](case, HERE/"census"/label/form,
                                    "mech_compact_closed_v2", selected)
        counts = collections.Counter()
        for site in trace["sites"]:
            counts[site["group"]] += site["hits_per_call"]
        assert counts["result packet stores"] == 18, (label, form, counts)
        if label == "B":
            assert counts["set fresh count"] == 3
            assert not (counts["reference increments"] or counts["reference decrements"] or counts["stack stores"])
        else:
            assert counts["reference increments"] >= 3 and counts["reference decrements"] >= 3
        results[f"{label}/{form}"] = {
            "counts": dict(counts), "Object_sha256": sha(obj),
            "trace_sha256": sha(HERE/"census"/label/form/"counts.json"),
            "output_sha256": trace["full_output_sha256"],
            "does_not_count_stack_frame_unwind": True,
        }
        print(label, form, dict(counts), flush=True)
assert len({item["output_sha256"] for item in results.values()}) == 1
write(HERE/"physical-work.json", results)
