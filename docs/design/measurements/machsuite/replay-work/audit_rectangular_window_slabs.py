"""Identify the removed per-row coordinate tests and bind them to timed code."""
from pathlib import Path
import sys

from attribute_window import decode
from audit_deinterleaved_halfword_packs import disassemble, live_words, verify
from audit_staged_packed_magnitude import arithmetic, classify, leaf
from recover_workers import digest, read, write

stem, parent = sys.argv[1:3]
if "--verify" in sys.argv:
    verify(stem)
    raise SystemExit

geometry = {"small": (8, 16, 16), "stock": (16, 32, 32), "large": (24, 40, 40)}
tests = {"small": (0x1c0, 0x1e4), "stock": (0x1d8, 0x1fc), "large": (0x1e4, 0x254)}
folder = Path(stem + "-proof")
folder.mkdir(exist_ok=True)
probes = read(Path(stem + "-probe-objects/results.json"))
assert len(probes) == 30
assert {case for case, fact in probes.items() if fact["changed"]} == {
    "stencil3d/" + size for size in geometry
}
evidence = {}
for size, (width, height, depth) in geometry.items():
    case = "stencil3d/" + size
    paths = {
        "A": Path(parent + "-qualified", case, "original", "entry.o"),
        "B": Path(stem + "-probe-objects", case, "entry.o"),
    }
    symbol, new = leaf(paths["B"])
    assert digest(paths["B"]) == probes[case]["sha256"]
    asm = {"A": disassemble(paths["A"], symbol), "B": new}
    decoded = {role: decode(body) for role, body in asm.items()}
    grid = read(Path("cases", case, "typed-inputs.json"))["source-grid"]["values"]
    assert len(grid) == width * height * depth
    first, last = tests[size]
    a, b = decoded.values()
    row_check = [a[pc][0] for pc in range(first, last + 1, 4)]
    assert row_check[-3:] == ["cmp", "ccmp", "b.lo"]
    coordinate_ops = ("umulh", "msub") if size == "large" else ("lsr", "and")
    assert all(op in row_check for op in coordinate_ops)
    assert not any(op in {"umulh", "msub", "lsr", "and", "ccmp"}
                   for op, _ in b.values())
    before_checks = height * depth
    interior_rows = (height - 2) * (depth - 2)
    assert f"0x{first:x}>" in next(
        args for pc,(op,args) in a.items()
        if pc > last and op == "b.lo" and args.endswith(f"+0x{first:x}>")
    )
    checks = dict(rows=before_checks, interior_rows=interior_rows,
                  removed_predicates=before_checks, ops=row_check,
                  instructions_before=before_checks * len(row_check),
                  coordinate_expansions_before={op:before_checks * row_check.count(op)
                                                for op in coordinate_ops})
    packing = {}
    for role, body in asm.items():
        (folder/(case.replace("/", "-") + "-" + role + ".asm")).write_text(body)
        [packing[role]] = [loop for loop in classify(body, False, 4) if loop["instructions"] == 26]
    evidence[case] = dict(
        symbol=symbol, objects={role:digest(obj) for role,obj in paths.items()},
        leaf_words={role:live_words(body)[1] for role,body in asm.items()},
        baseline=packing["A"], candidate=packing["B"],
        arithmetic={role:arithmetic(body, 4) for role,body in asm.items()},
        row_checks=checks,
    )
    print(case, checks, flush=True)
write(folder/"emitted.json", evidence)
