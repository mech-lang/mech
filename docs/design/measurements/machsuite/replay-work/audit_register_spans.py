"""Check both retained loops and the new reflected register schedule."""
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
            [(lo,hi,ops)] = [(x,y,h) for x,y,h in spans
                             if h["str"]==1 and h["csel"]==2 and h["cmp"]==1 and
                             h["ldur"]==1 and h["ldr"]==1 and h["cbnz"]==1]
            unit, = [(x,y,h) for x,y,h in spans if h["ldp"]==1 and h["stp"]==2 and h["csel"]==2]
            groups=[(x,y,h) for x,y,h in spans if h["ldp"]==2 and h["stp"]==4]
            assert len(groups)==int(role=="B")
            regions=[(a,b),(lo,hi),unit[:2]]+[g[:2] for g in groups]
            if groups:
                start, end, h=groups[0]
                assert sum(h.values())==27 and h["csel"]==9 and h["cmp"]==6
                assert sum(n for op,n in h.items() if op.startswith("ld"))==2
                assert sum(n for op,n in h.items() if op.startswith("st"))==4
                row["four"]=dict(first=start,last=end,instructions=sum(h.values()),ops=h)
            _, words = machine_words(asm)
            row[role]=dict(object_sha256=digest(file),regions=regions,ops=paired,
                    single=ops,unit=unit[2],words={pc:words[pc] for x,y in regions for pc in range(x,y+4,4)})
            row["arithmetic"][role]=dict(first=a,last=b,instructions=sum(paired.values()))
            row["pairs"][role]=row["arithmetic"][role]
        census=read(Path(previous+"-merge-profile/four-cell-census.json"))[case]
        assert census["groups"]*4==census["n"] and census["loaded_scratch_words"]==census["groups"]*8
        assert row["A"]["ops"]==row["B"]["ops"] and row["A"]["single"]==row["B"]["single"]
        row["traffic"]=dict(groups=census["groups"],old_scratch_reads=census["loaded_scratch_words"],new_scratch_reads=0,
                   saved_scratch_bytes=census["loaded_scratch_words"]*8,source_and_scratch_words_preserved=census["n"])
        print(case, row["traffic"], flush=True)
        report[case] = row
    write(path/"emitted.json", report)


stem, previous, *options = sys.argv[1:]
if options:
    verify(stem)
else:
    inspect(stem, previous)
