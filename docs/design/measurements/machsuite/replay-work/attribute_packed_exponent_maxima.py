"""Check the reached four-cell weight-update loop in Backprop Objects and links."""
from collections import Counter
from pathlib import Path
import re
from subprocess import check_output
import sys

from attribute_window import decode
from inspect_affine_tiles import branch
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write


def disassemble(path, output):
    assembly = check_output(
        [OBJDUMP, "-d", "--disassemble-symbols=_mech_compact_closed_v2", path],
        text=True,
    )
    output.write_text(assembly)
    raw = re.findall(r"(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+", assembly)
    address = int(raw[0][0], 16)
    return address, {int(pc, 16) - address: word for pc, word in raw}, decode(assembly)


def census(stem, parent, case, role, plan):
    before = role == "A"
    source = (Path(parent + "-qualified", case, "original") if before
              else Path(stem + "-probe-objects", case))
    artifacts = Path(stem + "-proof", case)
    artifacts.mkdir(parents=True, exist_ok=True)
    obj = source / "entry.o"
    meta = read(source / "entry.metadata.json")
    assert digest(obj) == meta["object_sha256"] and len(meta["map_square_folds"]) == 3
    address, words, code = disassemble(obj, artifacts / (role + "-object.asm"))

    found = []
    for end, (op, args) in code.items():
        if op != "b.lo":
            continue
        start = branch(args, address)
        if start is None or not 0 < end - start < 192:
            continue
        pc = list(range(start, end + 4, 4))
        counts = Counter(code[at][0] for at in pc)
        if (counts["fadd"] == 4 and counts["fsub.2d"] == 2
                and counts["stp"] == 1 and counts["ldp"] == 2
                and any("lsl #9" in code[q][1] for q in range(start - 100, start, 4))):
            found.append((pc, counts))
    [(pc, counts)] = found
    assert counts["fmul.2d"] == 6
    assert not any(op.startswith(("fma", "fmla", "fms", "fmls")) for op in counts)
    assert sum(counts[op] for op in counts if op.startswith("b")) == 1
    old_check = ["and.16b", "cmeq.2d", "orr.16b"]
    new_check = ["uzp2.4s", "shl.4s", "umax.4s"]
    assert [counts[k] for k in old_check] == [2 if before else 0] * 3
    assert [counts[k] for k in new_check] == [0 if before else 1] * 3
    stack_accesses = sum("[sp" in code[at][1] for at in pc)
    assert stack_accesses == 2
    assert len(pc) == (33 if before else 30)
    assert sum(code[at][1].startswith("q") for at in pc if code[at][0] == "ldp") == 2
    assert sum(code[at][1].startswith("q") for at in pc if code[at][0] == "stp") == 1

    data = read(Path("cases", case, "typed-inputs.json"))
    rows, columns = data["second-weights"]["shape"]
    assert rows == columns == 64
    assert "w2[r,c] - (a1[r] * d2[c]) * 0.01" in Path("cases", case, "main.mec").read_text()
    tiles = rows * columns // 4
    assert tiles == 1024
    addresses = {}
    if plan:
        for lane in ("entry", "whole"):
            actor = plan["actors"][lane][case][role]
            exe = Path(actor["path"], actor["binary"])
            assert digest(exe) == actor["binary_sha256"] and digest(exe.parent / "entry.o") == digest(obj)
            root, linked, _ = disassemble(exe, artifacts / f"{role}-{lane}.asm")
            assert all(linked[at] == words[at] for at in pc)
            addresses[lane] = root

    return dict(
        object=meta["object_sha256"], code_bytes=meta["code_bytes"], frame=meta["stack_bytes"],
        address=addresses, pc=pc, instructions=len(pc), operations=dict(counts),
        stack_accesses=stack_accesses, tiles_per_example=tiles,
        examples=data["examples"]["shape"][0],
    )


def verify(stem, parent, post):
    plan = read(Path(stem + "-matched/plan.json")) if post else None
    results = {}
    for size in ("small", "stock", "large"):
        case = "backprop/" + size
        before, after = [census(stem, parent, case, role, plan) for role in "AB"]
        assert before["address"] == after["address"]
        results[case] = dict(before=before, after=after)
        print(case, before["instructions"], "→", after["instructions"], "instructions per tile",
              after["tiles_per_example"], "tiles per example", flush=True)
    write(Path(stem + "-proof/results.json"), results)


if __name__ == "__main__":
    verify(sys.argv[1], sys.argv[2], "--linked" in sys.argv[3:])
