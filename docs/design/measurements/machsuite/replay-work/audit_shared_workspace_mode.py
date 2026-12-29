"""Verify that one mode read replaces the repeated checks in the packed regions."""
from pathlib import Path
import sys

from audit_packed_column_bias import SIZES, function, timed, update_loop
from recover_workers import digest, read, write

parent, trial, *flags = sys.argv[1:]
out = Path(trial + "-proof")
out.mkdir(exist_ok=True)
probes = read(Path(trial + "-probe-objects/results.json"))
changed = {case for case, row in probes.items() if row["changed"]}
assert len(probes) == 30 and changed == {"backprop/" + size for size in SIZES}
before = read(Path(parent + "-workspace-query-census/results.json"))
after = read(Path(trial + "-workspace-query-census/results.json"))
result = {}
for size in SIZES:
    case = "backprop/" + size
    roots = {role: Path(stem + "-qualified", case, "original")
             for role, stem in (("A", parent), ("B", trial))}
    objects = {role: directory / "entry.o" for role, directory in roots.items()}
    meta = {role: read(directory / "entry.metadata.json") for role, directory in roots.items()}
    for key in ("biased_column_product_leaf", "column_product_leaf", "fused_column_epilogues"):
        assert meta["A"][key] == meta["B"][key]
    for key in ("biased_column_product_leaf", "column_product_leaf"):
        symbol = "_" + meta["A"][key]["symbol"]
        assert function(objects["A"], symbol)[1] == function(objects["B"], symbol)[1]
    hot = {role: update_loop(file, "_.Lfn13") for role, file in objects.items()}
    assert hot["A"]["words"] == hot["B"]["words"]
    text = {role: {"object_sha256": digest(objects[role]), "stack_bytes": row["stack_bytes"],
                   "code_bytes": row["code_bytes"]} for role, row in meta.items()}
    modes = []
    for form in ("original", "decoded"):
        tag = f"{size}/{form}"
        for group, role in ((before,"A"), (after,"B")):
            root = roots[role].with_name(form)
            assert group[tag]["object_sha256"] == digest(root / "entry.o")
        modes.append([before[tag]["mode_queries"], after[tag]["mode_queries"]])
    assert modes[0] == modes[1]
    examples = read(Path("cases", case, "typed-inputs.json"))["examples"]["shape"][0]
    assert modes[0] == [21 * examples, 5 * examples + 1]
    result[case] = dict(text=text, update_loops=hot, mode_queries=modes[0])
    print(case, modes[0], [text[i]["code_bytes"] for i in "AB"], [text[i]["stack_bytes"] for i in "AB"], flush=True)
write(out / "emitted.json", result)
if "--timed" in flags:
    timed(trial, out, result)
