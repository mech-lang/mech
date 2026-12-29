"""Verify reached reads, writes and widened products in the exact halfword tail."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import sys

from audit_deinterleaved_halfword_packs import disassemble, live_words, verify
from audit_narrow_stencil_sums import HalfwordTrace, arithmetic
from audit_paired_stencil_edges import GEOMETRY, expected_result, inputs
from audit_staged_packed_magnitude import classify, leaf
from recover_workers import digest, read, write


def preflight(stem, parent):
    case = "stencil3d/large"
    probes = read(Path(stem + "-probe-objects/results.json"))
    assert len(probes) == 30
    assert {name for name, row in probes.items() if row["changed"]} == {case}
    out = Path(stem + "-proof")
    out.mkdir(exist_ok=True)
    paths = {"A": Path(parent + "-qualified", case, "original", "entry.o"),
             "B": Path(stem + "-probe-objects", case, "entry.o")}
    symbol, _ = leaf(paths["A"])
    assert digest(paths["B"]) == probes[case]["sha256"]
    assembly, words, bodies, pack = {}, {}, {}, {}
    for role, path in paths.items():
        asm = disassemble(path, symbol)
        assembly[role] = asm
        (out / f"stencil3d-large-{role}.asm").write_text(asm)
        words[role] = live_words(asm)[1]
        bodies[role] = arithmetic(asm, True)
        pack[role] = classify(asm, False, 2)
        assert not bodies[role]["stack_operands"]

    grid, factors = inputs(case)
    sizes = GEOMETRY["large"]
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
            assert a["packed_read_bytes"] - b["packed_read_bytes"] == rows * 7 * (16 - 4)
            assert a["ops"]["smull2.4s"] - b["ops"]["smull2.4s"] == rows
            assert b["instructions"] < a["instructions"]
        else:
            assert a["packed_read_bytes"] == b["packed_read_bytes"]
        if label == "fixture":
            counts = measures
            print(case, "instructions", a["instructions"], "→", b["instructions"],
                  "packed load bytes", a["packed_read_bytes"], "→", b["packed_read_bytes"],
                  "redundant result stores", repeated, "→ 0", flush=True)
        variants[label] = dict(measures=measures, result_writes=writes, halfword=halfword,
                               output_sha256=sha256(reference).hexdigest())
    write(out / "signed-bounds.json", variants)
    write(out / "emitted.json", {case: dict(
        symbol=symbol, objects={role: digest(path) for role, path in paths.items()},
        leaf_words=words, baseline=pack["A"], candidate=pack["B"], arithmetic=bodies,
        counts=counts, output_sha256=variants["fixture"]["output_sha256"],
        interior_rows=rows, repeated_stores=repeated,
    )})


stem, previous, *options = sys.argv[1:]
if options:
    verify(stem)
else:
    preflight(stem, previous)
