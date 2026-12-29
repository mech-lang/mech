"""Confirm physical allocation removal, unchanged products and timing addresses."""
from pathlib import Path
import sys

from audit_packed_column_bias import SIZES, function, timed, update_loop
from recover_workers import digest, read, write

parent, trial, *flags = sys.argv[1:]
out = Path(trial + "-proof")
out.mkdir(exist_ok=True)
probes = read(Path(trial + "-probe-objects/results.json"))
assert len(probes) == 30 and {case for case, row in probes.items() if row["changed"]} == {
    "backprop/" + size for size in SIZES
}
receipts = {role: read(Path(stem + "-reusable-allocation-sites/census.json"))
            for role, stem in (("A", parent), ("B", trial))}
result = {}
for size in SIZES:
    case = "backprop/" + size
    roots = {role: Path(stem + "-qualified", case, "original")
             for role, stem in (("A", parent), ("B", trial))}
    objects = {role: root / "entry.o" for role, root in roots.items()}
    meta = {role: read(root / "entry.metadata.json") for role, root in roots.items()}
    assert "borrowed_reshapes" not in meta["A"]
    assert meta["B"]["borrowed_reshapes"] == [
        dict(collection=7, input_shape=[3, 64], output_shape=[64, 3])
    ]
    assert digest(objects["B"]) == probes[case]["sha256"]
    for key in ("biased_column_product_leaf", "column_product_leaf"):
        assert meta["A"][key] == meta["B"][key]
        symbol = "_" + meta["A"][key]["symbol"]
        assert function(objects["A"], symbol)[1] == function(objects["B"], symbol)[1]
    hot = {role: update_loop(file, "_.Lfn13") for role, file in objects.items()}
    assert hot["A"]["words"] == hot["B"]["words"]
    text = {role: dict(object_sha256=digest(objects[role]), stack_bytes=row["stack_bytes"],
                      code_bytes=row["code_bytes"]) for role, row in meta.items()}
    for role in "AB":
        assert receipts[role][case]["object_sha256"] == text[role]["object_sha256"]
    assert receipts["A"][case]["output_sha256"] == receipts["B"][case]["output_sha256"]
    before, after = [receipts[role][case]["rows"] for role in "AB"]
    assert len(before) == 20 and len(after) == 19
    cell_shape = lambda row: (row["cells"], row["bytes"], row["zeroed"])
    same = [cell_shape(row) for row in after]
    assert same == [cell_shape(row) for row in before[:11] + before[12:]]
    assert cell_shape(before[11]) == (192, 1536, 0)
    steps = receipts["A"][case]["examples"]
    result[case] = dict(text=text, update_loops=hot, removed_request=before[11],
                        allocation_counts=[20 * steps, 19 * steps], omitted_copy_cells=192 * steps,
                        omitted_payload_bytes=1536 * steps)
    print(case, "omitted copy of", 192 * steps, "cells, requests", 20 * steps, "to", 19 * steps, flush=True)
write(out / "emitted.json", result)
if "--timed" in flags:
    timed(trial, out, result)
