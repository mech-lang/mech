"""Verify unchanged Stencil 3D addresses and measure reached packed arithmetic."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import json
import sys

from attribute_window import decode, loops
from audit_deinterleaved_halfword_packs import disassemble, live_words, verify
from audit_paired_stencil_edges import GEOMETRY, TRANSFER, StencilTrace, expected_result, inputs
from audit_staged_packed_magnitude import classify, leaf
from recover_workers import digest, read, write


class PlaneTrace(StencilTrace):
    def __init__(self, asm, values, coeff):
        super().__init__(asm, values, coeff)
        self.packed_loads = Counter()
        self.interior_stack_accesses = 0

    def transfer(self, op, args):
        registers, address, _ = TRANSFER.fullmatch(args).groups()
        _, at = self.read_pointer(address)
        stack, slots = self.regions["stack"]
        if self.arithmetic_started and op.startswith("ld"):
            lanes = registers.split(", ")
            width = {"q": 16, "w": 4}.get(lanes[0][0], 8)
            for name in ("pack", "output"):
                start, region = self.regions[name]
                if start <= at < start + len(region):
                    total = width * len(lanes)
                    self.packed_loads.update((name, byte) for byte in range(at - start, at - start + total))
        if self.arithmetic_started and stack <= at < stack + len(slots):
            self.interior_stack_accesses += 1
        super().transfer(op, args)


def vector_loop(asm):
    code = decode(asm)
    first, last, ops = min(
        (row for row in loops(code) if row[2]["mul.4s"] and row[2]["mla.4s"]),
        key=lambda row: row[1] - row[0],
    )
    return dict(first=first, last=last, instructions=sum(ops.values()), histogram=dict(ops),
                stack_operands=sum("[sp" in code[pc][1] for pc in range(first, last + 4, 4)))


def preflight(stem, parent):
    probes = read(Path(stem + "-probe-objects/results.json"))
    assert len(probes) == 30
    changed = {case for case, fact in probes.items() if fact["changed"]}
    assert changed == {"stencil3d/" + size for size in GEOMETRY}, changed
    folder = Path(stem + "-proof")
    folder.mkdir(exist_ok=True)
    evidence = {}
    for size, dimensions in GEOMETRY.items():
        case = "stencil3d/" + size
        paths = {"A": Path(parent + "-qualified", case, "original", "entry.o"),
                 "B": Path(stem + "-probe-objects", case, "entry.o")}
        assert digest(paths["B"]) == probes[case]["sha256"]
        symbol, _ = leaf(paths["A"])
        values, coeff = inputs(case)
        output, boundary = expected_result(values, coeff, dimensions)
        words, counts, packs, arithmetic, loads = {}, {}, {}, {}, {}
        for role, path in paths.items():
            asm = disassemble(path, symbol)
            (folder / (case.replace("/", "-") + "-" + role + ".asm")).write_text(asm)
            words[role] = live_words(asm)[1]
            [packs[role]] = [row for row in classify(asm, False, 4) if row["instructions"] == 26]
            arithmetic[role] = vector_loop(asm)
            trace = PlaneTrace(asm, values, coeff)
            counts[role] = trace.run_window()
            assert trace.copy_read == boundary
            assert trace.result_writes == Counter(dict.fromkeys(range(len(values)), 1))
            assert trace.regions["output"][1] == output
            loads[role] = trace.packed_loads
            counts[role]["interior_stack_accesses"] = trace.interior_stack_accesses
            counts[role]["arithmetic_visits"] = trace.visits[arithmetic[role]["first"]]
        assert loads["A"] == loads["B"] and loads["A"]
        assert packs["A"]["ops"] == packs["B"]["ops"]
        assert all(counts["A"]["ops"][op] == counts["B"]["ops"][op]
                   for op in ("mul.4s", "mla.4s", "add.4s"))
        assert counts["A"]["arithmetic_visits"] == counts["B"]["arithmetic_visits"]
        evidence[case] = dict(symbol=symbol, objects={role:digest(path) for role,path in paths.items()},
                              leaf_words=words, baseline=packs["A"], candidate=packs["B"],
                              arithmetic=arithmetic, counts=counts,
                              packed_loads_sha256=sha256(json.dumps(sorted(loads["A"].items())).encode()).hexdigest(),
                              output_sha256=sha256(output).hexdigest())
        a, b = (counts[role] for role in "AB")
        print(case, a["instructions"], "→", b["instructions"], "reached instructions, arithmetic",
              arithmetic["A"]["instructions"], "→", arithmetic["B"]["instructions"], "per group,",
              a["interior_stack_accesses"], "→", b["interior_stack_accesses"], "stack accesses", flush=True)
    write(folder / "emitted.json", evidence)


if __name__ == "__main__":
    stem, parent, *flags = sys.argv[1:]
    if "--timed" in flags:
        verify(stem)
    else:
        preflight(stem, parent)
