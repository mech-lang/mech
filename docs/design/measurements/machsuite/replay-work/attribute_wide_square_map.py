"""Compare the ordered weight-update loop across four and eight cells."""
from collections import Counter
from pathlib import Path
import sys

from attribute_packed_exponent_maxima import disassemble
from inspect_affine_tiles import branch
from recover_workers import digest, read, write


def census(stem, parent, case, role, plan):
    before = role == "A"
    source = (Path(parent + "-qualified", case, "original") if before
              else Path(stem + "-probe-objects", case))
    destination = Path(stem + "-proof", case)
    destination.mkdir(parents=True, exist_ok=True)
    obj = source / "entry.o"
    meta = read(source / "entry.metadata.json")
    assert digest(obj) == meta["object_sha256"] and len(meta["map_square_folds"]) == 3
    address, words, code = disassemble(obj, destination / (role + "-object.asm"))

    width = 4 if before else 8
    packs = width // 2
    found = []
    for end, (op, args) in code.items():
        if op not in ("b.lo", "b", "cbnz", "b.ne"):
            continue
        start = branch(args, address)
        if start is None or not 0 < end - start < 416:
            continue
        # A separate cold exit may share the body. Count continuing
        # instructions only along the path from its head to the backedge.
        pc = list(range(start, end + 4, 4))
        if op == "b":
            for branch_pc in pc[:-1]:
                branch_op, branch_args = code[branch_pc]
                if branch_op != "b.lo":
                    continue
                target = branch(branch_args, address)
                if target is not None and branch_pc < target <= end:
                    pc = list(range(start, branch_pc + 4, 4)) + list(range(target, end + 4, 4))
                    break
        counts = Counter(code[at][0] for at in pc)
        if (counts["fadd"] == width and counts["fsub.2d"] == packs
                and counts["stp"] == packs // 2 and counts["ldp"] == packs
                and any("lsl #9" in code.get(q, ("", ""))[1] for q in range(start - 192, start, 4))):
            found.append((pc, counts))
    # Two reached square updates have a 64-column stride. The earlier
    # block is the 64-by-64 weight update identified in the parent profile.
    found.sort(key=lambda region: region[0][0])
    assert len(found) == 2
    pc, counts = found[0]
    if before:
        parent_pc = read(Path(parent + "-proof/results.json"))[case]["after"]["pc"]
        assert pc == parent_pc
    assert counts["fmul.2d"] == packs * 3
    assert not any(op.startswith(("fma", "fmla", "fms", "fmls")) for op in counts)
    assert [counts[k] for k in ("uzp2.4s", "shl.4s", "umax.4s")] == [packs // 2] * 3
    assert sum(code[at][1].startswith("q") for at in pc if code[at][0] == "ldp") == packs
    assert sum(code[at][1].startswith("q") for at in pc if code[at][0] == "stp") == packs // 2
    stack = sum("[sp" in code[at][1] for at in pc)
    assert len(pc) == (30 if before else 52) and stack == 2

    fixture = read(Path("cases", case, "typed-inputs.json"))
    rows, columns = fixture["second-weights"]["shape"]
    assert rows == columns == 64 and columns % width == 0
    assert "w2[r,c] - (a1[r] * d2[c]) * 0.01" in Path("cases", case, "main.mec").read_text()
    tiles = rows * columns // width
    addresses = {}
    if plan:
        for lane in ("entry", "whole"):
            actor = plan["actors"][lane][case][role]
            exe = Path(actor["path"], actor["binary"])
            assert digest(exe) == actor["binary_sha256"] and digest(exe.parent / "entry.o") == digest(obj)
            root, linked, _ = disassemble(exe, destination / f"{role}-{lane}.asm")
            assert all(linked[at] == words[at] for at in pc)
            addresses[lane] = root

    return dict(
        object=meta["object_sha256"], code_bytes=meta["code_bytes"], frame=meta["stack_bytes"],
        address=addresses, pc=pc, width=width, instructions=len(pc), operations=dict(counts),
        stack_accesses=stack, tiles_per_example=tiles, examples=fixture["examples"]["shape"][0],
    )


def verify(stem, parent, post):
    plan = read(Path(stem + "-matched/plan.json")) if post else None
    results = {}
    for size in ("small", "stock", "large"):
        case = "backprop/" + size
        before, after = [census(stem, parent, case, role, plan) for role in "AB"]
        assert before["address"] == after["address"]
        results[case] = dict(before=before, after=after)
        print(case, before["instructions"] * 2, "→", after["instructions"], "instructions per eight cells",
              before["stack_accesses"] * 2, "→", after["stack_accesses"], "stack accesses", flush=True)
    write(Path(stem + "-proof/results.json"), results)


if __name__ == "__main__":
    verify(sys.argv[1], sys.argv[2], "--linked" in sys.argv[3:])
