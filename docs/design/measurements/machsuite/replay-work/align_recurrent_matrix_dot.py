"""Match Backprop's column-product helper address in an independent schedule."""
from pathlib import Path
import sys

from audit_deinterleaved_halfword_packs import disassemble, live_words
from audit_retired_loop_payloads import DOT_SYMBOL
from compare_halfword_pack_placement import compare
from recover_workers import digest, read, write

stem, previous = sys.argv[1:]
proof = Path(stem + "-proof")
facts = read(proof / "timed.json")
if all(stage["A"]["dot"]["address"] == stage["B"]["dot"]["address"]
       for stage in facts["primary"].values() if "dot" in stage["A"]):
    print("The Backprop column-product helper already matches in every primary pair.")
    sys.exit()

cases = {}
for size in ("small", "stock", "large"):
    case = "backprop/" + size
    entry = dict(symbol=DOT_SYMBOL, baseline=dict(first=0), candidate=dict(first=0),
                 objects={}, leaf_words={})
    for role, label in (("A", previous), ("B", stem)):
        obj = Path(label + "-qualified", case, "original", "entry.o")
        entry["objects"][role] = digest(obj)
        _, entry["leaf_words"][role] = live_words(disassemble(obj, DOT_SYMBOL))
    cases[case] = entry
write(proof / "emitted.json", cases)
compare(stem, "dot", previous, center_parent=True)
