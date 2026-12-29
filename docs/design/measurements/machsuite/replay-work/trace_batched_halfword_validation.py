"""Trace the actual packed input bank and validation from the emitted ARM instructions."""
from collections import Counter
from pathlib import Path
import re
import sys

from audit_carried_sparse_prefix import FixedTrace
from recover_workers import read, write


def lanes(bits, width, count):
    return [(bits >> (width * i)) & ((1 << width) - 1) for i in range(count)]


def packed(values, width):
    mask = (1 << width) - 1
    return sum((value & mask) << (i * width) for i, value in enumerate(values))


def signed(value, width):
    return (value ^ (1 << (width - 1))) - (1 << (width - 1))


class PackTrace(FixedTrace):
    def __init__(self, asm, values):
        super().__init__(
            asm, [("output", 0x100000, []), ("grid", 0x300000, values)],
            [], 0, 0)
        self.source = b"".join(x.to_bytes(8, "little", signed=True) for x in values)
        self.read_bytes = Counter()
        self.bytes_written = {}
        self.pack_bytes = set()

    def load_bytes(self, ptr, size):
        offset = ptr - 0x300000
        assert 0 <= offset <= len(self.source) - size, (hex(ptr), size)
        self.read_bytes.update(range(offset, offset + size))
        return int.from_bytes(self.source[offset:offset + size], "little")

    def transfer(self, op, args):
        match = re.fullmatch(r"(.+?), \[([^\]]+)\](!|, #[-\dxabcdef]+)?", args)
        assert match, args
        regs, address, update = match.groups()
        base, ptr = self.read_pointer(address)
        if op == "ld4.8h":
            names = re.findall(r"v\d+", regs)
            assert len(names) == 4 and update is None
            words = lanes(self.load_bytes(ptr, 64), 64, 8)
            for lane, name in enumerate(names):
                self.save(name, packed([(word >> (lane * 16)) & 65535 for word in words], 16))
            return
        if update == "!":
            self.assign(base, ptr)
        for reg in regs.split(", "):
            size = 2 if op == "strh" else {"q": 16, "w": 4}.get(reg[0], 8)
            if op.startswith("ld"):
                self.save(reg, self.load_bytes(ptr, size))
            else:
                if reg.startswith("q") or op == "strh":
                    self.pack_bytes.update(range(ptr, ptr + size))
                bits = self.raw(reg) & ((1 << (size * 8)) - 1)
                for i, value in enumerate(bits.to_bytes(size, "little")):
                    assert ptr + i not in self.bytes_written
                    self.bytes_written[ptr + i] = value
            ptr += size
        if update and update != "!":
            self.assign(base, self.value(base) + self.value(update[2:]))

    def vector(self, op, parts):
        code, form = op.split(".")
        to, *source = parts
        values = [self.raw(word) for word in source]
        if code in ("mov", "orr"):
            result = values[0] | (values[-1] if code == "orr" else 0)
        else:
            n = int(form[:-1])
            width = dict(b=8, h=16, s=32, d=64)[form[-1]]
            if code in ("movi", "dup"):
                result = packed([values[0]] * n, width)
            elif code == "abs":
                result = packed([abs(signed(x, width)) for x in lanes(values[0], width, n)], width)
            elif code.startswith("sqxtn"):
                size = n if code == "sqxtn" else n // 2
                wide = lanes(values[0], 2 * width, size)
                low = -1 << (width - 1)
                high = -low - 1
                narrowed = [max(low, min(high, signed(x, 2 * width))) for x in wide]
                prior = [] if code == "sqxtn" else lanes(self.raw(to), width, size)
                result = packed([*prior, *narrowed], width)
            elif code == "umaxp":
                both = [x for value in values for x in lanes(value, width, n)]
                result = packed([max(a, b) for a, b in zip(both[::2], both[1::2])], width)
            else:
                a, b = (lanes(value, width, n) for value in values)
                assert code in ("umax", "cmhi"), op
                result = packed(
                    [max(x, y) if code == "umax" else -int(x > y) for x, y in zip(a, b)], width)
        self.save(to, result)

    def execute(self, stop, role):
        code = self.asm
        pc = 0
        while not stop(pc):
            assert sum(self.counts.values()) < 120_000, (role, hex(pc))
            op, args = code[pc]
            args = args.split(";", 1)[0].strip()
            parts = args.split(", ")
            self.counts[op] += 1
            self.visits[pc] += 1
            next_pc = pc + 4
            if op == "b" or (op.startswith("b.") and self.condition(op[2:])):
                next_pc = self.branch(args)
            elif op.startswith("b."):
                pass
            elif op in ("cbz", "cbnz"):
                if bool(self.value(parts[0])) == (op == "cbnz"):
                    next_pc = self.branch(args)
            elif op in ("ldp", "stp", "ldr", "str", "strh", "ld4.8h"):
                self.transfer(op, args)
            elif op in ("add", "sub", "subs", "orr", "and"):
                out, left, *right = parts
                a, b = self.value(left), self.operands(right)
                if op == "subs":
                    self.subtract_flags(a, b, left.startswith("w"))
                self.assign(out, {"add": a+b, "sub": a-b, "subs": a-b, "orr": a | b, "and": a & b}[op])
            elif op == "cmp":
                self.subtract_flags(self.value(parts[0]), self.operands(parts[1:]), parts[0].startswith("w"))
            elif op == "csel":
                to, yes, no, cc = parts
                self.assign(to, self.value(yes if self.condition(cc) else no))
            elif op == "cset":
                self.assign(parts[0], int(self.condition(parts[1])))
            elif op in ("mov", "uxtb"):
                value = self.value(parts[1])
                self.assign(parts[0], value & 255 if op == "uxtb" else value)
            elif op == "movk":
                to, word, shift = parts
                offset = self.value(shift.split()[1])
                keep = ~ (65535 << offset)
                self.assign(to, (self.value(to) & keep) | (self.value(word) << offset))
            elif op == "mov.d":
                self.vector(op, parts)
                assert self.value(parts[0]) == 0, (role, hex(pc), parts)
            elif "." in op:
                self.vector(op, parts)
            else:
                assert op in ("pacibsp", "nop"), (role, hex(pc), op, args)
            pc = next_pc

    def run_pack(self, begin, end, role, values):
        code = self.asm
        if role == "A":
            move = next(pc for pc in code if pc > end and code[pc][0] == "mov.d")
            stop = next(pc + 4 for pc in code if pc > move and code[pc][0] == "cbnz")
        else:
            back = next(pc for pc in code if pc > end and code[pc][0] == "b"
                        and self.branch(code[pc][1]) < begin)
            assert code[back + 4][0] == "mov" and code[back + 8][0] == "b"
            stop = self.branch(code[back + 8][1])
            if len(values) % 32:
                stop = next(pc + 4 for pc in code if pc >= stop and code[pc][0] == "cbnz")

        self.execute(lambda pc: pc == stop, role)
        groups = self.visits[begin]
        assert groups == self.visits[end] == len(values) // 32
        assert self.read_bytes == Counter(dict.fromkeys(range(len(self.read_bytes)), 1))
        assert len(self.read_bytes) == 8 * len(values)
        assert len(self.pack_bytes) * 4 == len(self.read_bytes)
        addresses = sorted(self.pack_bytes)
        assert addresses == list(range(addresses[0], addresses[0] + len(addresses)))
        result = bytes(self.bytes_written[at] for at in addresses)
        expected = b"".join(x.to_bytes(2, "little", signed=True) for x in values[:len(addresses)//2])
        assert result == expected
        group_instructions = sum(self.visits[pc] for pc in range(begin, end + 4, 4))
        if role == "B":
            assert self.counts["mov.d"] == (groups + 3) // 4
            assert self.counts["ld4.8h"] == 4 * groups and self.counts["sqxtn.2s"] == 0
        return dict(groups=groups, grid_bytes=len(self.read_bytes), pack_bytes=len(result),
                    group_instructions=group_instructions, to_scalar=self.counts["mov.d"],
                    instructions=sum(self.counts.values()), ops=self.counts, pcs=list(self.visits))


if __name__ == "__main__":
    [stem] = sys.argv[1:]
    folder = Path(stem + "-proof")
    facts = read(folder / "emitted.json")
    assert set(facts) == {"stencil2d/" + size for size in ("small", "stock", "large")}
    results = {}
    for case, proof in facts.items():
        values = read(Path("cases", case, "typed-inputs.json"))["source-grid"]["values"]
        stage = {}
        for role, path in zip("AB", ("baseline", "candidate"), strict=True):
            asm = (folder / (case.replace("/", "-") + "-" + role + ".asm")).read_text()
            record = proof[path]
            stage[role] = PackTrace(asm, values).run_pack(record["first"], record["last"], role, values)
        results[case] = stage
        print(case, *((role, row["groups"], row["instructions"], row["to_scalar"]) for role, row in stage.items()))
    write(folder / "pack-trace.json", results)
