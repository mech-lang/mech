"""Check the exact uncovered stores of a halfword window tail."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import sys

from attribute_window import decode, loops
from audit_deinterleaved_halfword_packs import disassemble, live_words, verify
from audit_narrow_stencil_sums import HalfwordTrace, arithmetic
from audit_padded_halfword_stencil_rows import OutputPackedTrace
from audit_paired_stencil_edges import GEOMETRY, expected_result, inputs
from audit_staged_packed_magnitude import classify, leaf
from recover_workers import digest, read, write


def verify_case(stem, parent, case, out, probes):
    size = case.split("/")[-1]
    paths = {"A": Path(parent + "-qualified", case, "original", "entry.o"),
             "B": Path(stem + "-probe-objects", case, "entry.o")}
    symbol, _ = leaf(paths["A"])
    assert digest(paths["B"]) == probes[case]["sha256"]
    assembly, words, bodies, pack = {}, {}, {}, {}
    for role, path in paths.items():
        asm = disassemble(path, symbol)
        assembly[role] = asm
        (out / f"stencil3d-{size}-{role}.asm").write_text(asm)
        words[role] = live_words(asm)[1]
        bodies[role] = arithmetic(asm, True)
        [pack[role]] = classify(asm, False, 2)
        assert not bodies[role]["stack_operands"]

    grid, factors = inputs(case)
    sizes = GEOMETRY[size]
    row_cells = sizes[0] - 2
    rows = (sizes[1] - 2) * (sizes[2] - 2)
    repeated = rows * (8 - row_cells % 8)
    variants = {}
    for label, data in (("fixture", grid), *[(str(value), [value] * len(grid))
                          for value in (-5462, -5461, 5461, 5462)]):
        reference, edges = expected_result(data, factors, sizes)
        measures, writes = {}, {}
        halfword = label not in ("-5462", "5462")
        for role in "AB":
            trace = HalfwordTrace(assembly[role], data, factors)
            measures[role] = trace.run()
            assert trace.copy_read == edges, (label, role)
            assert trace.regions["output"][1] == reference, (label, role)
            assert len(trace.result_writes) == len(data)
            writes[role] = sum(trace.result_writes.values())
            assert bool(trace.counts["add.8h"]) == halfword
            if role == "B" or not halfword:
                assert trace.result_writes == Counter(dict.fromkeys(range(len(data)), 1))
        a, b = (measures[role] for role in "AB")
        assert a["packed_write_bytes"] == b["packed_write_bytes"]
        if halfword:
            assert writes["A"] - writes["B"] == repeated
            assert a["packed_read_bytes"] == b["packed_read_bytes"]
            for op in ("smull.4s", "smull2.4s", "smlal.4s", "smlal2.4s", "add.8h"):
                assert a["ops"][op] == b["ops"][op]
            assert a["ops"]["sshll.2d"] - b["ops"]["sshll.2d"] == rows
        else:
            assert a["packed_read_bytes"] == b["packed_read_bytes"]
        if label == "fixture":
            counts = measures
            print(case, "instructions", a["instructions"], "→", b["instructions"],
                  "packed load bytes", a["packed_read_bytes"], "→", b["packed_read_bytes"],
                  "redundant result stores", repeated, "→ 0", flush=True)
        variants[label] = dict(measures=measures, result_writes=writes, halfword=halfword,
                               output_sha256=sha256(reference).hexdigest())
    return dict(
        symbol=symbol, objects={role: digest(path) for role, path in paths.items()},
        leaf_words=words, baseline=pack["A"], candidate=pack["B"], arithmetic=bodies,
        counts=counts, output_sha256=variants["fixture"]["output_sha256"],
        interior_rows=rows, repeated_stores=repeated,
    ), variants


def verify_planar(stem, parent, case, out, probes):
    paths = {"A": Path(parent + "-qualified", case, "original", "entry.o"),
             "B": Path(stem + "-probe-objects", case, "entry.o")}
    symbol, _ = leaf(paths["A"])
    assert digest(paths["B"]) == probes[case]["sha256"]
    fixture = Path("cases", case)
    values = read(fixture / "typed-inputs.json")
    grid = values["source-grid"]["values"]
    factors = values["filter"]["values"]
    output = read(fixture / "typed-fixture.json")["expected"]
    reference = b"".join(int(v).to_bytes(8, "little", signed=True) for v in output)
    assert len(grid) == len(output) == 8192 and all(int(v) == v for v in output)
    words, bodies, pack, counts, writes = {}, {}, {}, {}, {}
    for role, path in paths.items():
        asm = disassemble(path, symbol)
        (out / f"stencil2d-stock-{role}.asm").write_text(asm)
        words[role] = live_words(asm)[1]
        # The nine-tap planar body uses widening multiply-accumulate
        # directly, so it has no halfword add to mark the main loop.
        code = decode(asm)
        lo, hi, ops = min((part for part in loops(code)
                          if part[2]["smlal.4s"] == 24 and part[2]["smull.4s"] == 3),
                         key=lambda part: part[1] - part[0])
        bodies[role] = dict(first=lo, last=hi, instructions=sum(ops.values()), ops=ops,
                            stack_operands=sum("[sp" in code[pc][1] for pc in range(lo, hi+4, 4)))
        [pack[role]] = classify(asm, False, 2)
        assert not bodies[role]["stack_operands"]
        trace = OutputPackedTrace(asm, grid, factors)
        counts[role] = trace.run()
        assert trace.regions["output"][1] == reference
        assert len(trace.result_writes) == len(grid)
        writes[role] = sum(trace.result_writes.values())
        if role == "B":
            assert trace.result_writes == Counter(dict.fromkeys(range(len(grid)), 1))
    a, b = (counts[role] for role in "AB")
    # The fixture's valid extent covers 126 rows by 62 columns.
    rows = 126
    repeated = rows * 2
    assert writes["A"] - writes["B"] == repeated
    assert a["packed_read_bytes"] == b["packed_read_bytes"]
    assert a["packed_write_bytes"] == b["packed_write_bytes"]
    for op in ("smull.4s", "smull2.4s", "smlal.4s", "smlal2.4s"):
        assert a["ops"][op] == b["ops"][op]
    assert a["ops"]["sshll.2d"] - b["ops"]["sshll.2d"] == rows
    print(case, "instructions", a["instructions"], "→", b["instructions"],
          "dupe result stores", repeated, "→ 0", flush=True)
    return dict(
        symbol=symbol, objects={role: digest(path) for role, path in paths.items()},
        leaf_words=words, baseline=pack["A"], candidate=pack["B"], arithmetic=bodies,
        counts=counts, output_sha256=sha256(reference).hexdigest(),
        interior_rows=rows, repeated_stores=repeated, result_writes=writes,
    )


def preflight(stem, parent):
    probes = read(Path(stem + "-probe-objects/results.json"))
    assert len(probes) == 30
    cases = [name for name, row in probes.items() if row["changed"]]
    assert set(cases) == {"stencil2d/stock", "stencil3d/stock", "stencil3d/large"}, cases
    out = Path(stem + "-proof")
    out.mkdir(exist_ok=True)
    facts, limits = {}, {}
    for case in cases:
        if case == "stencil2d/stock":
            facts[case] = verify_planar(stem, parent, case, out, probes)
        else:
            facts[case], limits[case] = verify_case(stem, parent, case, out, probes)
    write(out / "signed-bounds.json", limits)
    write(out / "emitted.json", facts)


stem, previous, *options = sys.argv[1:]
if options:
    verify(stem)
else:
    preflight(stem, previous)
