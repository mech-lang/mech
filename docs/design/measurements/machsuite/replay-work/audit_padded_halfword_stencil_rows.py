"""Trace short packed rows and check the lifetime of every scratch byte."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import sys

from audit_deinterleaved_halfword_packs import disassemble, live_words, verify
from audit_narrow_stencil_sums import HalfwordTrace, arithmetic
from audit_paired_stencil_edges import GEOMETRY, TRANSFER, expected_result, inputs
from audit_staged_packed_magnitude import classify, leaf
from recover_workers import digest, read, write


class OutputPackedTrace(HalfwordTrace):
    def __init__(self, asm, grid, coefficients):
        super().__init__(asm, grid, coefficients)
        self.live_packing = bytearray(len(grid) * 8)
        self.read_packed_locations = Counter()
        self.scan_bytes = 0
        self.padding_writes = {}

    def transfer(self, op, args):
        registers, address, update = TRANSFER.fullmatch(args).groups()
        base, pointer = self.read_pointer(address)
        output, region = self.regions["output"]
        words = registers.split(", ")
        width = 2 if op in ("strh", "ldrh") else {"q": 16, "w": 4, "h": 2, "s": 4}.get(words[0][0], 8)
        total = width * len(words)
        load = op.startswith("ld")
        if not output <= pointer < output + len(region):
            grid, source = self.regions["grid"]
            if load and not self.arithmetic_started and grid <= pointer < grid + len(source):
                self.scan_bytes += total
            return super().transfer(op, args)
        at = pointer - output
        assert at + total <= len(region), (op, args)
        if update == "!":
            self.assign(base, pointer)
        if load:
            assert self.arithmetic_started
            assert all(self.live_packing[at:at + total]), (op, args, at)
            self.packed_reads += total
            self.read_packed_locations.update(range(at, at + total))
        elif self.arithmetic_started:
            assert at % 8 == total % 8 == 0, (op, args)
            self.result_writes.update(range(at // 8, (at + total) // 8))
            self.live_packing[at:at + total] = bytes(total)
        else:
            self.packed_writes += total
            self.live_packing[at:at + total] = b"\1" * total
        for register in words:
            register = ("d" + register[1:] if register[0] in "hs" else register)
            span = slice(at, at + width)
            if load:
                self.save(register, int.from_bytes(region[span], "little"))
            else:
                value = self.raw(register) & ((1 << (width * 8)) - 1)
                region[span] = value.to_bytes(width, "little")
                if not self.arithmetic_started and op == "strh":
                    self.padding_writes[at] = value
            at += width
        if update and update != "!":
            self.assign(base, self.value(base) + self.value(update[2:]))


def emitted(stem, parent):
    probes = read(Path(stem + "-probe-objects/results.json"))
    case = "stencil3d/small"
    assert len(probes) == 30
    assert {name for name, row in probes.items() if row["changed"]} == {case}
    out = Path(stem + "-proof")
    out.mkdir(exist_ok=True)
    grid, factors = inputs(case)
    paths = {"A": Path(parent + "-qualified", case, "original", "entry.o"),
             "B": Path(stem + "-probe-objects", case, "entry.o")}
    symbol, _ = leaf(paths["A"])
    assert digest(paths["B"]) == probes[case]["sha256"]
    assembly, words, body, packs, counts = {}, {}, {}, {}, {}
    variants = {}
    sizes = GEOMETRY["small"]
    for role, path in paths.items():
        asm = disassemble(path, symbol)
        assembly[role] = asm
        (out / f"stencil3d-small-{role}.asm").write_text(asm)
        words[role] = live_words(asm)[1]
        body[role] = arithmetic(asm, role == "B")
        [packs[role]] = classify(asm, False, 2 if role == "B" else 4)
        assert not body[role]["stack_operands"]

    for label, data in (("fixture", grid), *[(str(cap), [cap] * len(grid))
                                             for cap in (-5462, -5461, 5461, 5462)]):
        reference, boundary = expected_result(data, factors, sizes)
        record = {}
        for role in "AB":
            worker = OutputPackedTrace(assembly[role], data, factors)
            run = worker.run()
            assert worker.copy_read == boundary, (label, role)
            assert worker.result_writes == Counter(dict.fromkeys(range(len(data)), 1)), (label, role)
            assert worker.regions["output"][1] == reference
            takes_halfwords = role == "B" and label not in ("-5462", "5462")
            assert bool(run["ops"]["add.8h"]) == takes_halfwords
            if takes_halfwords:
                rows = (sizes[1] - 2) * (sizes[2] - 2)
                assert run["ops"]["add.8h"] == rows * 5
                assert run["ops"]["smull.4s"] == run["ops"]["smull2.4s"] == rows
                assert run["packed_read_bytes"] == rows * 7 * 16
                pads = (len(data) * 8 - 4, len(data) * 8 - 2)
                assert all(worker.padding_writes[at] == 0 for at in pads)
                assert all(worker.read_packed_locations[at] and worker.read_packed_locations[at + 1]
                           for at in pads)
            record[role] = dict(**run, scans=worker.scan_bytes,
                                final_stores=sum(worker.result_writes.values()),
                                padding=worker.padding_writes)
        if label == "fixture":
            counts = record
            a, b = (counts[r] for r in "AB")
            assert a["scans"] == b["scans"]
            assert b["packed_write_bytes"] == a["packed_write_bytes"] // 2 + 4
            assert b["packed_read_bytes"] * 3 == a["packed_read_bytes"] * 2
            assert b["instructions"] < a["instructions"]
            print("Small Stencil 3D reached instructions", a["instructions"], "→", b["instructions"],
                  "packed reads", a["packed_read_bytes"], "→", b["packed_read_bytes"],
                  "packed writes", a["packed_write_bytes"], "→", b["packed_write_bytes"], flush=True)
        else:
            variants[label] = {
                role: dict(counts=row, halfword=bool(row["ops"]["add.8h"]))
                for role, row in record.items()
            }
    write(out / "signed-bounds.json", variants)
    write(out / "emitted.json", {case: dict(
        symbol=symbol, objects={role: digest(path) for role, path in paths.items()},
        leaf_words=words, baseline=packs["A"], candidate=packs["B"], arithmetic=body,
        counts=counts, output_sha256=sha256(expected_result(grid, factors, sizes)[0]).hexdigest())})


if __name__ == "__main__":
    stem, parent, *flags = sys.argv[1:]
    if "--timed" in flags:
        verify(stem)
    else:
        emitted(stem, parent)
