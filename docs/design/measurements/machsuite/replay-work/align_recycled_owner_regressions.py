"""Match internal leaf addresses on unrelated cases whose Objects compare equal."""
from pathlib import Path
import sys

from audit_deinterleaved_halfword_packs import disassemble, live_words
from compare_halfword_pack_placement import compare
from recover_workers import digest, write

stem, parent = sys.argv[1:3]
facts = {}
for case in ("ellpack/stock", "spmv/stock"):
    symbol = "_.Lfn6"
    entry = dict(symbol=symbol, baseline=dict(first=0), candidate=dict(first=0),
                 objects={}, leaf_words={})
    for role, prefix in (("A", parent), ("B", stem)):
        obj = Path(prefix + "-qualified", case, "original", "entry.o")
        entry["objects"][role] = digest(obj)
        _, entry["leaf_words"][role] = live_words(disassemble(obj, symbol))
    assert entry["objects"]["A"] == entry["objects"]["B"]
    assert entry["leaf_words"]["A"] == entry["leaf_words"]["B"]
    facts[case] = entry
write(Path(stem + "-proof/regression-leaves.json"), facts)
compare(stem, "regression-leaves", parent, center_parent=True, proof_name="regression-leaves.json")
