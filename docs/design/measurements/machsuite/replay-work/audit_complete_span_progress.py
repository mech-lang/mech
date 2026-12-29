"""Verify the whole single-span loop and the retained paired loop."""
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
        files = {"A": Path(previous+"-qualified", case, "original", "entry.o"),
                 "B": Path(stem+"-probe-objects", case, "entry.o")}
        row = dict(objects={r:digest(file) for r,file in files.items()},
                   arithmetic={}, pairs={})
        assert row["objects"]["B"] == probes[case]["sha256"]
        for role, file in files.items():
            asm = disassemble(file)
            (path / f"{case.replace('/', '-')}-{role}.asm").write_text(asm)
            code = decode(asm)
            spans = loops(code)
            [(a,b,paired)] = [(lo,hi,ops) for lo,hi,ops in spans
                              if ops["str"] == 2 and ops["csel"] == 4 and
                              ops["ldr"] + ops["ldur"] == 4]
            assert sum(paired.values()) == 16
            if role == "A":
                found = [(lo,hi,ops) for lo,hi,ops in spans
                         if ops["str"] == 1 and ops["csel"] == 3 and ops["cmp"] == 4 and
                         ops["ldur"] == 2 and ops["ldr"] == 2]
            else:
                found = [(lo,hi,ops) for lo,hi,ops in spans
                         if ops["str"] == 1 and ops["csel"] == 2 and ops["cmp"] == 1 and
                         ops["ldur"] == 1 and ops["ldr"] == 1 and ops["cbnz"] == 1]
            [(lo,hi,ops)] = found
            _, words = machine_words(asm)
            row[role] = dict(object_sha256=digest(file), regions=[[lo,hi],[a,b]], ops=ops,
                             words={pc:words[pc] for start,end in ((lo,hi),(a,b))
                                    for pc in range(start,end+4,4)})
            row["arithmetic"][role] = dict(first=lo,last=hi,instructions=sum(ops.values()))
            row["pairs"][role] = dict(first=a,last=b,instructions=sum(paired.values()))
        counts = [row["arithmetic"][r]["instructions"] for r in "AB"]
        assert counts[1] < counts[0]
        print(case, f"{counts[0]} → {counts[1]} instructions for one output", flush=True)
        report[case] = row
    write(path/"emitted.json", report)


stem, previous, *options = sys.argv[1:]
if options:
    verify(stem)
else:
    inspect(stem, previous)
