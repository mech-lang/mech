"""Verify sum dependence depth, exact results and unchanged packing work."""
from hashlib import sha256
from pathlib import Path
import re
import sys

from attribute_window import decode
from audit_deinterleaved_halfword_packs import disassemble, live_words, verify
from audit_narrow_stencil_sums import HalfwordTrace, arithmetic
from audit_padded_halfword_stencil_rows import OutputPackedTrace
from audit_paired_stencil_edges import GEOMETRY, expected_result, inputs
from audit_staged_packed_magnitude import classify, leaf
from recover_workers import digest, read, write


def dependency_depth(asm, loop, op):
    depths = {}
    reached = []

    def vector(operand):
        reg = re.match(r"^[qvdshb](\d+)(?:\D|$)", operand)
        return int(reg[1]) if reg else None

    instructions = decode(asm)
    for pc in range(loop["first"], loop["last"] + 4, 4):
        instruction, operands = instructions[pc]
        parts = operands.split(";", 1)[0].strip().split(", ")
        if instruction.startswith(("st", "b", "cb", "tb")):
            continue
        destination = vector(parts[0])
        if destination is None:
            continue
        if instruction == op:
            assert len(parts) == 3 and all(vector(x) is not None for x in parts), (pc, parts)
            depth = 1 + max(depths.get(vector(x), 0) for x in parts[1:])
            reached.append(dict(pc=pc, operands=parts, depth=depth))
            depths[destination] = depth
        elif instruction.startswith("mov.") and len(parts) == 2:
            depths[destination] = depths.get(vector(parts[1]), 0)
        else:
            depths[destination] = 0
            if instruction == "ldp" and vector(parts[1]) is not None:
                depths[vector(parts[1])] = 0
    assert reached
    return dict(depth=max(row["depth"] for row in reached), adds=len(reached), operations=reached)


def preflight(stem, baseline):
    probes = read(Path(stem + "-probe-objects/results.json"))
    changed = {case for case, row in probes.items() if row["changed"]}
    assert len(probes) == 30 and changed == {"stencil3d/" + size for size in GEOMETRY}, changed
    out = Path(stem + "-proof")
    out.mkdir(exist_ok=True)
    evidence, caps = {}, {}
    for case in sorted(changed):
        size = case.split("/")[1]
        narrowed = size != "small"
        paths = {"A": Path(baseline + "-qualified", case, "original", "entry.o"),
                 "B": Path(stem + "-probe-objects", case, "entry.o")}
        symbol, aa = leaf(paths["A"])
        bb = disassemble(paths["B"], symbol)
        assert digest(paths["B"]) == probes[case]["sha256"]
        words, loops, packs, depends = {}, {}, {}, {}
        for role, asm in (("A", aa), ("B", bb)):
            (out / (case.replace("/", "-") + "-" + role + ".asm")).write_text(asm)
            words[role] = live_words(asm)[1]
            loops[role] = arithmetic(asm, narrowed)
            [packs[role]] = classify(asm, False, 2 if narrowed else 4)
            depends[role] = dependency_depth(asm, loops[role], "add.8h" if narrowed else "add.4s")
        a, b = depends["A"], depends["B"]
        assert a["adds"] == b["adds"] and a["depth"] == 5 and b["depth"] == 3, (case, a, b)
        assert loops["A"]["stack_operands"] == loops["B"]["stack_operands"] == 0

        grid, factors = inputs(case)
        shape = GEOMETRY[size]
        counts = {}
        bounds = {}
        scenarios = [("fixture", grid)]
        if narrowed or size == "small":
            scenarios += [(str(x), [x] * len(grid)) for x in (-5462, -5461, 5461, 5462)]
        for key, values in scenarios:
            exact, border_reads = expected_result(values, factors, shape)
            entries = {}
            for role, asm in (("A", aa), ("B", bb)):
                if narrowed:
                    trace = HalfwordTrace(asm, values, factors)
                else:
                    trace = OutputPackedTrace(asm, values, factors)
                row = trace.run()
                assert trace.copy_read == border_reads
                assert trace.regions["output"][1] == exact and len(trace.result_writes) == len(grid)
                assert bool(row["ops"]["add.8h"]) == (narrowed and key not in ("-5462", "5462"))
                entries[role] = row
            if key == "fixture":
                counts = entries
            else:
                bounds[key] = entries
        for field in ("packed_read_bytes", "packed_write_bytes"):
            assert counts["A"][field] == counts["B"][field], (case, field, counts)
        caps[case] = bounds
        evidence[case] = dict(
            symbol=symbol, objects={role: digest(path) for role, path in paths.items()},
            leaf_words=words, baseline=packs["A"], candidate=packs["B"], arithmetic=loops,
            counts=counts, dependencies=depends,
            output_sha256=sha256(expected_result(grid, factors, shape)[0]).hexdigest(),
        )
        print(case, "dependent adds", a["depth"], "→", b["depth"],
              "reached instructions", counts["A"]["instructions"], "→", counts["B"]["instructions"],
              "leaf bytes", len(words["A"])*4, "→", len(words["B"])*4, flush=True)
    write(out / "emitted.json", evidence)
    write(out / "signed-bounds.json", caps)


if __name__ == "__main__":
    stem, baseline, *flags = sys.argv[1:]
    if flags == ["--timed"]:
        verify(stem)
    else:
        assert not flags
        preflight(stem, baseline)
