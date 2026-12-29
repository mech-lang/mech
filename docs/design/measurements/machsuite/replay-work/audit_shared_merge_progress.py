"""Verify both merge ranges share one offset and retain unshifted high-cursor updates."""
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
            decoded = decode(asm)
            spans = [(lo, hi, ops) for lo, hi, ops in loops(decoded)
                     if ops["str"] == 2 and ops["csel"] == 4 and
                     ops["ldr"] + ops["ldur"] == 4]
            [(lo, hi, ops)] = spans
            if role == "B":
                subtractions = [arg for pc, (op, arg) in decoded.items()
                                if lo <= pc <= hi and op == "sub"]
                assert len(subtractions) <= 2
                assert all("lsl" not in arg for arg in subtractions)
            _, words = machine_words(asm)
            row[role] = dict(object_sha256=digest(file), regions=[[lo, hi]], ops=ops,
                             words={pc: words[pc] for pc in range(lo, hi+4, 4)})
            row["arithmetic"][role] = dict(first=lo, last=hi, instructions=sum(ops.values()))
        assert row["A"]["ops"]["cmp"] == 3
        assert row["B"]["ops"]["cmp"] == 2
        a, b = (row["arithmetic"][r]["instructions"] for r in "AB")
        assert b < a
        print(case, f"{a} → {b} instructions per pair, four loads, two stores", flush=True)
        report[case] = row
    write(path / "emitted.json", report)


stem, previous, *options = sys.argv[1:]
if options:
    verify(stem)
else:
    inspect(stem, previous)
