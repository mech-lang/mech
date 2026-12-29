"""Count reached score and direction updates in the finite recurrence."""
from pathlib import Path
import re
import subprocess
import sys

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write


prior, trial = sys.argv[1:3]
timed = "--timed" in sys.argv
path = Path(trial + "-proof")
path.mkdir(exist_ok=True)
probes = read(Path(trial + "-probe-objects/results.json"))
cases = sorted(k for k, row in probes.items() if row["changed"])
assert cases == ["nw/large", "nw/small", "nw/stock"] and len(probes) == 30


def machine(path):
    text = subprocess.check_output([OBJDUMP, "-d",
        "--disassemble-symbols=_mech_compact_closed_v2", path], text=True)
    raw = re.findall(r"(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+", text)
    base = int(raw[0][0], 16)
    return text, decode(text), base, {int(a, 16) - base: word for a, word in raw}


def loop_summary(opcodes, words, loop):
    head, latch, counters = loop
    assert opcodes[latch][0] == "b"
    exit_branch, = [pc for pc in range(head, latch, 4) if opcodes[pc][0] == "b.hs"]
    assert exit_branch > latch - 24
    return dict(head=head, latch=latch, instructions=sum(counters.values()),
                exit_skip=(latch - exit_branch) // 4,
                exit_stack_skip=sum("[sp" in opcodes[pc][1] for pc in range(exit_branch+4, latch+4, 4)),
                stack_operands=sum("[sp" in opcodes[pc][1] for pc in range(head, latch+4, 4)),
                opcodes=dict(counters), words=[words[pc] for pc in range(head, latch+4, 4)])


results = {}
for case in cases:
    size = case.split("/")[1]
    results[case] = {}
    for role in "AB":
        if role == "A":
            folder = Path(prior + "-qualified", case, "original")
        else:
            folder = Path(trial + "-probe-objects", case)
        meta = read(folder / "entry.metadata.json")
        proof, = meta["score_row_runs"]
        obj = folder / "entry.o"
        assert digest(obj) == meta["object_sha256"]
        if role == "B":
            assert probes[case]["sha256"] == meta["object_sha256"]
        asm, ops, _, words = machine(obj)
        (path / f"{size}-{role}.asm").write_text(asm)
        scalar, = [loop for loop in loops(ops) if loop[1] - loop[0] < 240
                   and loop[2]["strb"] == loop[2]["ldrb"] == 1 and loop[2]["str"] >= 1
                   and loop[2]["csel"] >= 3]
        scalar = loop_summary(ops, words, scalar)
        assert scalar["opcodes"]["b.lt"] == 1
        result = dict(bytes=meta["code_bytes"], frame=meta["stack_bytes"],
                      object_sha256=digest(obj), geometry=proof, scalar=scalar)
        rows = proof["rows"] - 1
        columns = proof["columns"] - 1
        # Checked borders have magnitude bounded by their distance from
        # the origin. Every update adds +/-1 to one preceding neighbor.
        # Thus the finite fixtures stay within rows+columns of zero.
        source = Path("cases", case, "main.mec").read_text()
        assert "0i64 - offset." in source
        assert "true => 1i64 | false => 0i64 - 1i64" in source
        assert "up := scores[cell(row - 1u64, column)] - 1i64" in source
        assert "left := scores[cell(row, column - 1u64)] - 1i64" in source
        assert rows + columns < 2**30
        groups, tail = divmod(columns, 4)
        result["cells"] = rows * columns
        result["groups"] = rows * groups
        result["scalar_cells"] = rows * tail
        count = tail * scalar["instructions"] - (scalar["exit_skip"] if tail else 0)
        stack = tail * scalar["stack_operands"] - (scalar["exit_stack_skip"] if tail else 0)
        if groups:
            packed, = [loop for loop in loops(ops) if loop[1] - loop[0] < 240
                       and loop[2]["sqxtn.2s"] and loop[2]["smax.4s"] == 4
                       and loop[2]["ldp"] == loop[2]["stp"] == loop[2]["str"] == 1]
            packed = loop_summary(ops, words, packed)
            assert packed["opcodes"]["cbnz"] == 1
            transfers = []
            broadcasts = []
            for pc in range(packed["head"], packed["latch"] + 4, 4):
                op, args = ops[pc]
                if op == "sxtw" or (op == "mov.s" and args.endswith("[3]")) or (op.startswith("dup") and ", w" in args):
                    transfers.append(pc)
                if op == "dup.4s" and ", v" in args:
                    broadcasts.append(pc)
            result["carry_transfers"] = transfers
            result["lane_broadcasts"] = broadcasts
            if role == "B":
                assert not transfers and len(broadcasts) == 1
            else:
                assert len(transfers) == 6 and not broadcasts
            assert all(ops[pc][0] != "bl" for pc in range(packed["head"], packed["latch"]+4, 4))
            result["packed"] = packed
            count += groups * packed["instructions"] - packed["exit_skip"]
            stack += groups * packed["stack_operands"] - packed["exit_stack_skip"]
        result["loop_instructions"] = rows * count
        result["loop_stack_operands"] = rows * stack
        if timed:
            primary = read(Path(trial + "-matched/plan.json"))
            alternate = read(Path(trial + "-placement-" + size, "plan.json"))
            actors = [(lane + "/primary", primary["actors"][lane][case][role])
                      for lane in ("entry", "whole")]
            actors.extend((lane, actors[role]) for lane, actors in alternate["actors"].items())
            result["linked"] = {}
            for link, actor in actors:
                binary = Path(actor["path"], actor["binary"])
                assert digest(binary) == actor["binary_sha256"]
                assert digest(binary.parent / "entry.o") == digest(obj)
                _, _, base, linked = machine(binary)
                for loop in [scalar] + ([packed] if groups else []):
                    assert [linked[pc] for pc in range(loop["head"], loop["latch"]+4, 4)] == loop["words"]
                result["linked"][link] = base
        results[case][role] = result
    a, b = results[case].values()
    assert a["cells"] == b["cells"] == b["groups"]*4 + b["scalar_cells"]
    assert a["groups"] == b["groups"] and a["scalar_cells"] == b["scalar_cells"]
    assert a["geometry"] == b["geometry"]
    if timed:
        assert a["linked"] == b["linked"]
    print(case, "SIMD body", [x["packed"]["instructions"] for x in (a,b)], "cells", a["cells"], b["groups"], b["scalar_cells"],
          [x["loop_instructions"] for x in (a,b)], [x["loop_stack_operands"] for x in (a,b)], flush=True)
write(path / "attribution.json", results)
