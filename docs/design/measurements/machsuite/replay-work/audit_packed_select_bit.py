"""Verify that the cursor bit and value share flags without materialized constants."""
from pathlib import Path
import sys

from attribute_window import decode, loops
from audit_shared_right_lane_products import disassemble, machine_words
from audit_typed_fold_literals import verify
from recover_workers import digest, read, write


def inspect(stem, previous):
    path = Path(stem + "-proof")
    path.mkdir(exist_ok=True)
    probes = read(Path(stem + "-probe-objects/results.json"))
    cases = {case for case, row in probes.items() if row["changed"]}
    assert cases == {f"merge/{size}" for size in ("small", "stock", "large")}, cases
    report = {}
    for case in sorted(cases):
        files = {"A": Path(previous + "-qualified",case,"original","entry.o"),
                 "B": Path(stem + "-probe-objects",case,"entry.o")}
        row = dict(objects={r:digest(p) for r,p in files.items()}, arithmetic={})
        assert row["objects"]["B"] == probes[case]["sha256"]
        for role, file in files.items():
            asm = disassemble(file)
            (path / f"{case.replace('/', '-')}-{role}.asm").write_text(asm)
            spans = [(lo,hi,ops) for lo,hi,ops in loops(decode(asm))
                     if ops["ldr"] == 4 and ops["str"] == 2 and (ops["csel"], ops["cset"]) == ((4, 0) if role == "A" else (2, 2))]
            [(lo, hi, ops)] = spans
            _, words = machine_words(asm)
            row[role] = dict(object_sha256=digest(file), regions=[[lo, hi]], ops=ops,
                             words={pc: words[pc] for pc in range(lo, hi+4, 4)})
            row["arithmetic"][role] = dict(first=lo, last=hi, instructions=sum(ops.values()))
        assert all(row[r]["ops"]["cmp"] == 3 for r in "AB")
        assert row["A"]["ops"]["mov"] == 2
        assert row["B"]["ops"].get("mov", 0) == 0
        a, b = (row["arithmetic"][r]["instructions"] for r in "AB")
        assert b == a - 2
        print(case, f"{a} → {b} instructions per pair, no per-pair constant moves", flush=True)
        report[case] = row
    write(path / "emitted.json", report)


stem, previous, *options = sys.argv[1:]
if options:
    verify(stem)
else:
    inspect(stem, previous)
