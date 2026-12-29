"""Count reached boundary copies in the same signed-window leaves used for timing."""
from collections import Counter
from pathlib import Path
import re
import sys

from audit_deinterleaved_halfword_packs import disassemble, live_words, verify
from audit_shared_sparse_tails import MASK
from audit_staged_packed_magnitude import arithmetic, classify, leaf
from recover_workers import digest, read, write
from trace_checked_word_planes import WordPlaneTrace
from trace_batched_halfword_validation import lanes, packed, signed

GEOMETRY = {"small": (8, 16, 16), "stock": (16, 32, 32), "large": (24, 40, 40)}
TRANSFER = re.compile(r"(.+?), \[([^\]]+)\](!|, #[-\dxabcdef]+)?")
BRANCHES = ("b.", "cb", "tb")


class StencilTrace(WordPlaneTrace):
    def __init__(self, asm, values, coefficients):
        super().__init__(asm, values)
        self.regions = {
            "grid": (0x300000, bytearray(self.source)),
            "coefficients": (self.filter_address, bytearray(
                b"".join(value.to_bytes(8, "little", signed=True) for value in coefficients))),
            "output": (0x100000, bytearray(len(self.source))),
            "pack": (0x700000, bytearray(len(self.source) // 2)),
            "stack": (0x8f0000, bytearray(0x10000)),
        }
        self.ready = {name: bytearray([int(name in ("grid", "coefficients"))]) * len(region)
                      for name, (_, region) in self.regions.items()}
        self.registers["x3"] = 0x700000
        self.copy_read = Counter()
        self.result_writes = Counter()
        self.copy_leaf_ops = Counter()
        self.arithmetic_started = False

    def transfer(self, op, args):
        regs, address, update = TRANSFER.fullmatch(args).groups()
        base, ptr = self.read_pointer(address)
        if update == "!":
            self.assign(base, ptr)
        words = regs.split(", ")
        width = {"q": 16, "w": 4}.get(words[0][0], 8)
        total = width * len(words)
        [(name, at, region)] = [(name, ptr - start, region)
                                for name, (start, region) in self.regions.items()
                                if 0 <= ptr - start <= len(region) - total]
        ready = self.ready[name]
        load = op.startswith("ld")
        if name == "coefficients":
            self.arithmetic_started = True
        if load and name == "grid" and self.arithmetic_started:
            assert at % 8 == total % 8 == 0
            self.copy_read.update(range(at // 8, (at + total) // 8))
            self.copy_leaf_ops[op] += 1
        if not load and name == "output" and self.arithmetic_started:
            assert at % 8 == total % 8 == 0
            self.result_writes.update(range(at // 8, (at + total) // 8))
        for reg in words:
            span = slice(at, at + width)
            if load:
                assert all(ready[span]), (op, args, name, at)
                self.save(reg, int.from_bytes(region[span], "little"))
            else:
                assert name not in ("grid", "coefficients"), (op, args, name)
                region[span] = (self.raw(reg) & ((1 << (8 * width)) - 1)).to_bytes(width, "little")
                ready[span] = b"\1" * width
            at += width
        if update and update != "!":
            self.assign(base, self.value(base) + self.value(update[2:]))

    def vector(self, op, args):
        kind, form = op.split(".")
        if kind in ("sshll", "sshll2"):
            start = 2 if kind == "sshll2" else 0
            words = lanes(self.raw(args[1]), 32, 4)[start:start + 2]
            shift = self.value(args[2])
            self.save(args[0], packed([signed(word, 32) << shift for word in words], 64))
        elif kind in ("mul", "mla", "add"):
            width = {"d": 64, "s": 32}[form[-1]]
            count = int(form[:-1])
            into, a, b = args
            left, right, acc = (lanes(self.raw(reg), width, count) for reg in (a, b, into))
            if kind == "add":
                result = [l + r for l, r in zip(left, right)]
            else:
                result = [l * r + (v if kind == "mla" else 0) for l, r, v in zip(left, right, acc)]
            self.save(into, packed(result, width))
        else:
            super().vector(op, args)

    def run_window(self):
        pc = 0
        for _ in range(900_000):
            op, args = self.asm[pc]
            args = args.split(";", 1)[0].strip()
            fields = args.split(", ")
            self.counts[op] += 1
            self.visits[pc] += 1
            if op.startswith("ret"):
                break
            next_pc = pc + 4
            if op == "b" or (op.startswith("b.") and self.condition(op[2:])):
                next_pc = self.branch(args)
            elif op.startswith("b."):
                pass
            elif op in ("cbz", "cbnz", "tbz", "tbnz"):
                cond = self.value(fields[0])
                if op.startswith("tb"):
                    cond &= 1 << self.value(fields[1])
                if bool(cond) == op.endswith("nz"):
                    next_pc = self.branch(args)
            elif op in ("ldr", "ldur", "ldp", "str", "stur", "stp"):
                self.transfer(op, args)
            elif op in ("add", "sub", "subs", "orr", "and", "lsl"):
                out, left, *right = fields
                a, b = self.value(left), self.operands(right)
                if op == "subs":
                    self.subtract_flags(a, b, left.startswith("w"))
                self.assign(out, {"add": a+b, "sub": a-b, "subs": a-b, "orr": a|b,
                                  "and": a&b, "lsl": a << (b & 63)}[op])
            elif op == "cmp":
                self.subtract_flags(self.value(fields[0]), self.operands(fields[1:]),
                                    fields[0].startswith("w"))
            elif op == "cset":
                self.assign(fields[0], int(self.condition(fields[1])))
            elif op in ("mov", "uxtb"):
                value = self.raw(fields[1])
                self.save(fields[0], value & 255 if op == "uxtb" else value)
            elif op == "movk":
                out, word, shift = fields
                step = self.value(shift.split()[1])
                mask = 65535 << step
                self.assign(out, (self.value(out) & ~mask) | (self.value(word) << step))
            elif "." in op:
                self.vector(op, fields)
            else:
                assert op in ("pacibsp", "autibsp", "nop"), (hex(pc), op, args)
            pc = next_pc
        else:
            raise AssertionError("window leaf did not terminate")
        assert self.value("x0") == 0 and self.registers["sp"] == 0x900000
        return dict(instructions=sum(self.counts.values()), ops=self.counts,
                    branches=sum(n for op, n in self.counts.items()
                                 if op == "b" or op.startswith(BRANCHES)),
                    copy_loads=sum(self.copy_leaf_ops.values()),
                    pair_copies=self.copy_leaf_ops["ldp"])


def expected_result(values, coeff, dimensions):
    w, h, z = dimensions
    plane = w * h
    interior = {i for i in range(len(values)) if
                0 < i % w < w-1 and 0 < i // w % h < h-1 and 0 < i // plane < z-1}
    output = list(values)
    for i in interior:
        total = sum(values[i+d] for d in (1, -1, w, -w, plane, -plane))
        output[i] = coeff[0] * values[i] + coeff[1] * total
    boundary = Counter(dict.fromkeys(set(range(len(values))) - interior, 1))
    return b"".join(x.to_bytes(8, "little", signed=True) for x in output), boundary


def inputs(case):
    fields = read(Path("cases", case, "typed-inputs.json"))
    return fields["source-grid"]["values"], fields["coefficients"]["values"]


def preflight(stem, parent, baseline_only=False):
    if not baseline_only:
        probes = read(Path(stem + "-probe-objects/results.json"))
        assert len(probes) == 30
        assert {case for case, fact in probes.items() if fact["changed"]} == {
            "stencil3d/" + size for size in GEOMETRY
        }
    folder = Path(stem + "-proof")
    folder.mkdir(exist_ok=True)
    evidence = {}
    for size, dimensions in GEOMETRY.items():
        case = "stencil3d/" + size
        paths = {"A": Path(parent + "-qualified", case, "original", "entry.o")}
        if not baseline_only:
            paths["B"] = Path(stem + "-probe-objects", case, "entry.o")
            assert digest(paths["B"]) == probes[case]["sha256"]
        symbol, _ = leaf(paths["A"])
        values, coeff = inputs(case)
        expected, boundary = expected_result(values, coeff, dimensions)
        machine, copies, packed_loop, arithmetic_loop = {}, {}, {}, {}
        for role, obj in paths.items():
            asm = disassemble(obj, symbol)
            machine[role] = live_words(asm)[1]
            (folder / (case.replace("/", "-") + "-" + role + ".asm")).write_text(asm)
            [packed_loop[role]] = [row for row in classify(asm, False, 4) if row["instructions"] == 26]
            arithmetic_loop[role] = arithmetic(asm, 4)
            tracer = StencilTrace(asm, values, coeff)
            copies[role] = tracer.run_window()
            assert tracer.copy_read == boundary, (case, role, "edge byte addresses")
            assert tracer.result_writes == Counter(dict.fromkeys(range(len(values)), 1))
            assert tracer.regions["output"][1] == expected, (case, role, "final words")
        print(case, {role:{key:row[key] for key in ("instructions", "branches", "copy_loads", "pair_copies")}
                     for role,row in copies.items()}, flush=True)
        if baseline_only:
            continue
        a, b = (copies[role] for role in "AB")
        assert b["instructions"] < a["instructions"]
        assert b["branches"] < a["branches"]
        assert all(a["ops"][op] == b["ops"][op] for op in ("mul.4s", "mla.4s", "add.4s"))
        w, h, z = dimensions
        bulk = 2 * w * h + 2 * w * (z - 2)
        assert a["pair_copies"] == 0 and b["pair_copies"] * 4 == bulk
        assert a["copy_loads"] - b["copy_loads"] == bulk // 4
        evidence[case] = dict(
            symbol=symbol, objects={r:digest(p) for r,p in paths.items()}, leaf_words=machine,
            baseline=packed_loop["A"], candidate=packed_loop["B"], arithmetic=arithmetic_loop,
            counts=copies, bulk_copy_cells=bulk, exterior_cells=len(boundary),
        )
    if not baseline_only:
        write(folder / "emitted.json", evidence)


if __name__ == "__main__":
    stem, parent, *options = sys.argv[1:]
    if "--verify" in options:
        verify(stem)
    else:
        preflight(stem, parent, "--baseline-only" in options)
