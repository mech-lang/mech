"""Bind exact checked Stencil 3D tail traffic to the measured worker code."""
from pathlib import Path
import sys

from attribute_window import decode, loops
from audit_deinterleaved_halfword_packs import disassemble, live_words, verify
from audit_staged_packed_magnitude import arithmetic, classify, leaf
from recover_workers import digest, read, write

stem, parent = sys.argv[1:3]
if "--verify" in sys.argv:
    verify(stem)
    raise SystemExit

geometry = {"small": (8, 16, 16), "stock": (16, 32, 32), "large": (24, 40, 40)}
folder = Path(stem + "-proof")
folder.mkdir(exist_ok=True)
probes = read(Path(stem + "-probe-objects/results.json"))
assert len(probes) == 30
assert {case for case, item in probes.items() if item["changed"]} == {
    "stencil3d/" + size for size in geometry
}
evidence = {}
for size, (width, height, depth) in geometry.items():
    case = "stencil3d/" + size
    paths = {"A": Path(parent + "-qualified", case, "original", "entry.o"),
             "B": Path(stem + "-probe-objects", case, "entry.o")}
    symbol, new = leaf(paths["B"])
    assert digest(paths["B"]) == probes[case]["sha256"]
    asm = {"A": disassemble(paths["A"], symbol), "B": new}
    packing, row_loop, full_loop, tally = {}, {}, {}, {}
    full_groups = (width - 2) // 4
    assert (width - 2) % 4 == 2
    for role, body in asm.items():
        (folder / (case.replace("/", "-") + "-" + role + ".asm")).write_text(body)
        [packing[role]] = [pack for pack in classify(body, False, 4)
                           if pack["instructions"] == 26]
        row_loop[role] = row = arithmetic(body, 4)
        code = decode(body)
        inner = [end - start + 4 for start, end, _ in loops(code)
                 if row["first"] <= start <= end < row["last"]]
        assert len(inner) == int(full_groups > 1)
        full_loop[role] = sum(inner) // 4
        reached = [code[pc] for pc in range(row["first"], row["last"] + 1, 4)]
        wload = sum(op in {"ldr", "ldur"} and arg.startswith("q") for op, arg in reached)
        nload = sum(op in {"ldr", "ldur"} and arg.startswith("d") for op, arg in reached)
        stores = sum(op in {"str", "stur"} and arg.startswith("q") for op, arg in reached)
        assert (wload, nload, stores) == ((14, 0, 4) if role == "A" else (7, 7, 3))
        assert not any(op == "fmov" for op, _ in reached)
        assert not any("[sp" in arg for _, arg in reached)
        tally[role] = dict(
            instructions=row["instructions"] + full_loop[role] * (full_groups - 1),
            operand_bytes=7 * 16 * (full_groups + (role == "A")) + nload * 8,
            output_bytes=(2 * full_groups + (2 if role == "A" else 1)) * 16,
        )
    assert full_loop["A"] == full_loop["B"]
    interior_rows = (height - 2) * (depth - 2)
    per_row_saved = {key:tally["A"][key] - tally["B"][key] for key in tally["A"]}
    assert per_row_saved["instructions"] > 0, (case, per_row_saved)
    assert (per_row_saved["operand_bytes"], per_row_saved["output_bytes"]) == (56, 16)
    saved = {key: count * interior_rows for key,count in per_row_saved.items()}
    evidence[case] = dict(
        symbol=symbol, objects={role: digest(obj) for role, obj in paths.items()},
        leaf_words={role: live_words(body)[1] for role, body in asm.items()},
        baseline=packing["A"], candidate=packing["B"], arithmetic=row_loop,
        interior_rows=interior_rows, full_groups=full_groups, tally=tally, saved=saved,
    )
    print(case, "interior rows", interior_rows, "per call eliminated", saved, flush=True)
write(folder / "emitted.json", evidence)
