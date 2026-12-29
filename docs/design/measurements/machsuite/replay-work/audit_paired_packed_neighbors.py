"""Locate the exact loop that advances the two independent origin lanes."""
from itertools import product
from pathlib import Path
import sys

from attribute_window import decode, loops
from audit_shared_right_lane_products import disassemble, machine_words
from audit_typed_fold_literals import verify
from recover_workers import digest, read, write


def loop_region(assembly):
    matches = [
        (lo, hi, ops)
        for lo, hi, ops in loops(decode(assembly))
        if ops["fdiv.2d"] == 1 and ops["fadd.2d"] == 5 and ops["fcmeq.2d"] == 1
    ]
    return min(matches, key=lambda q: q[1]-q[0])


def record_model(case):
    inputs = read(Path("cases", case, "typed-inputs.json"))
    counts = inputs["counts"]["values"]
    width = round(len(counts)**(1/3))
    occupancy = dict(zip(product(range(width), repeat=3), counts, strict=True))
    original = removed = 0
    for center, count in occupancy.items():
        pairs = count//2
        neighbors = product(*(range(max(0,x-1), min(x+2,width)) for x in center))
        spans = sum(occupancy[q] != 0 for q in neighbors)
        original += pairs*spans
        if count % 2 and pairs > 1:
            removed += (pairs-1)*(spans-1)
    return dict(pair_records=original, pair_records_removed=removed,
                note="Fixture schedule model for borrowed inputs with a trailing singleton")


def inspect(stem, previous):
    path = Path(stem + "-proof")
    path.mkdir(exist_ok=True)
    probes = read(Path(stem + "-probe-objects/results.json"))
    cases = {case for case, row in probes.items() if row["changed"]}
    assert cases == {"md-grid/stock", "md-grid/large"}, cases
    report = {}
    for case in sorted(cases):
        files = {"A": Path(previous + "-qualified", case, "original", "entry.o"),
                 "B": Path(stem + "-probe-objects", case, "entry.o")}
        row = dict(objects={r:digest(p) for r,p in files.items()},
                   arithmetic={}, record_model=record_model(case))
        assert row["objects"]["B"] == probes[case]["sha256"]
        for role, file in files.items():
            asm = disassemble(file)
            (path / f"{case.replace('/', '-')}-{role}.asm").write_text(asm)
            lo, hi, ops = loop_region(asm)
            _, words = machine_words(asm)
            row[role] = dict(object_sha256=digest(file), regions=[[lo,hi]], ops=ops,
                             words={pc: words[pc] for pc in range(lo,hi+4,4)})
            row["arithmetic"][role] = dict(first=lo,last=hi,instructions=sum(ops.values()))
        for op in ("fdiv.2d", "fadd.2d", "fmul.2d", "fsub.2d", "fcmeq.2d"):
            assert row["A"]["ops"][op] == row["B"]["ops"][op], (case,op)
        print(case, row["arithmetic"], row["record_model"], flush=True)
        report[case] = row
    write(path / "emitted.json", report)


stem, previous, *options = sys.argv[1:]
if options:
    verify(stem)
else:
    inspect(stem, previous)
