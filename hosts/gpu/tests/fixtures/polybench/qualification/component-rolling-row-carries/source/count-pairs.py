"""Count the original and decoded Seidel row loops in the exact linked Objects."""
from collections import Counter
import json
from pathlib import Path
import runpy
import sys

here = Path(__file__).resolve().parent
old = here.parent / "compact-ordered-reduction-producers" / "qualified-scoped" / "entry"
new = here / "qualified" / "entry"
tools = here.parent / "row-run-projection-suite"
sys.path.insert(0, str(tools))
helper = runpy.run_path(str(tools / "count-native.py"))

def check(form, role):
    form_path = (old if role == "previous" else new) / "seidel-2d" / form
    ins = helper["disassemble"](form_path / "entry.o")
    metadata = json.loads((form_path / "entry.metadata.json").read_text())
    phase, = metadata["numeric_phases"]
    assert phase["symbol"] == "mech_compact_numeric_5"
    assert phase["row_runs"] == [[56, 87, 9, 3]]

    if role == "previous":
        first, branch, end = 0x390, 0x3d4, 0x3f0
        tail = []
    else:
        first, branch, end = 0x3ac, 0x424, 0x43c
        tail = list(range(0x440, 0x474, 4))
    path = list(range(first, end, 4))
    assert ins[branch]["op"] == "cbz" and ins[end-4]["op"] == "b"
    assert int(ins[end-4]["args"].split()[0], 16) == first
    assert len(path) == (24 if role == "previous" else 36)
    mnemonic = Counter(ins[pc]["op"] for pc in path)
    factor = 1 if role == "previous" else 2
    assert [mnemonic[k] for k in ("ldr", "fadd", "fdiv", "str")] == [
        3 * factor, 8 * factor, factor, factor,
    ]
    tags = {}
    for pc in path + tail:
        if ins[pc]["op"] in {"b", "cbz"}:
            continue
        group = ("tail" if pc in tail else "loop") + " " + ins[pc]["op"]
        tags[pc] = group

    divisions = [pc for pc, op in ins.items() if op["op"] == "fdiv"]
    for pc in divisions:
        tags.setdefault(pc, "ordinary fdiv" if pc == divisions[-1] else "cold fdiv")
    report = helper["run_counts"](
        form_path, here / "instruction-probes" / role / form, phase["symbol"], tags,
    )
    counts = Counter()
    for rec in report["sites"]:
        counts[rec["group"]] += rec["hits_per_call"]
    cells = counts["loop fdiv"] + counts["tail fdiv"]
    assert cells == 28878 and counts["ordinary fdiv"] == 2 and counts["cold fdiv"] == 0
    assert counts["loop fadd"] + counts["tail fadd"] == cells * 8
    assert counts["loop ldr"] + counts["tail ldr"] == cells * 3
    assert counts["loop str"] + counts["tail str"] == cells
    return {
        "object_sha256": report["object_sha256"],
        "prepared_code_bytes": phase["code_bytes"],
        "steady_machine_instructions": len(path),
        "cells_per_continuing_iteration": factor,
        "steady_opcode_counts": dict(mnemonic),
        "counts_per_call": dict(counts),
        "timed_calls": 0,
    }

data = {}
for role in ("previous", "current"):
    data[role] = {form: check(form, role) for form in ("original", "decoded")}
    assert data[role]["original"] == data[role]["decoded"]

(here / "physical.json").write_text(json.dumps(data, indent=2) + "\n")
print(json.dumps(data, indent=2))
