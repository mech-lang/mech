"""Trace the actual halfword arithmetic, validation, and output on each changed object."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import sys

from attribute_window import decode, loops
from audit_deinterleaved_halfword_packs import disassemble, live_words, verify
from audit_paired_stencil_edges import BRANCHES, GEOMETRY, TRANSFER, StencilTrace, expected_result, inputs
from audit_staged_packed_magnitude import classify, leaf
from recover_workers import digest, read, write
from trace_batched_halfword_validation import lanes, packed, signed


class HalfwordTrace(StencilTrace):
    def __init__(self, asm, grid, coefficients):
        super().__init__(asm, grid, coefficients)
        self.packed_reads = 0
        self.packed_writes = 0

    def vector(self, op, args):
        kind, form = op.split(".")
        if kind in ("smull", "smull2", "smlal", "smlal2"):
            assert form == "4s"
            dest, a, b = args
            start = 4 if kind.endswith("2") else 0
            left, right = ([signed(v, 16) for v in lanes(self.raw(r), 16, 8)[start:start+4]] for r in (a, b))
            acc = [signed(v, 32) for v in lanes(self.raw(dest), 32, 4)] if kind.startswith("smlal") else [0]*4
            answers = [x*y+z for x,y,z in zip(left,right,acc)]
            assert all(-(1<<31) <= a < (1<<31) for a in answers)
            self.save(dest, packed(answers, 32))
        elif op == "add.8h":
            dest, a, b = args
            left, right = ([signed(v, 16) for v in lanes(self.raw(r), 16, 8)] for r in (a,b))
            answers = [x+y for x,y in zip(left,right)]
            assert all(-32768 <= a < 32768 for a in answers)
            self.save(dest, packed(answers, 16))
        elif op in ("sshll.4s", "sshll2.4s"):
            start = 4 if kind.endswith("2") else 0
            words = lanes(self.raw(args[1]), 16, 8)[start:start+4]
            self.save(args[0], packed([signed(word, 16) << self.value(args[2]) for word in words], 32))
        else:
            super().vector(op, args)

    def transfer(self, op, args):
        regs, address, upd = TRANSFER.fullmatch(args).groups()
        _, ptr = self.read_pointer(address)
        start, region = self.regions["pack"]
        count = len(regs.split(", "))
        width = 2 if op in ("ldrh", "strh") else {"q": 16, "w": 4, "h": 2, "s": 4}.get(regs[0], 8)
        if start <= ptr < start + len(region):
            if op.startswith("ld"):
                self.packed_reads += width * count
            else:
                self.packed_writes += width * count
        if op in ("strh", "ldrh") or regs[0] in "hs":
            assert start <= ptr <= start + len(region) - width and count == 1 and not upd
            at = ptr - start
            if op.startswith("ld"):
                assert all(self.ready["pack"][at:at+width])
                value = int.from_bytes(region[at:at+width], "little")
                self.save("d" + regs[1:] if regs[0] in "hs" else regs, value)
            else:
                value = self.raw("d" + regs[1:] if regs[0] in "hs" else regs)
                region[at:at+width] = (value & ((1 << (width*8))-1)).to_bytes(width,"little")
                self.ready["pack"][at:at+width] = b"\1"*width
            return
        super().transfer(op, args)

    def run(self, on_call=None):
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
            elif op == "bl" and on_call is not None:
                on_call(self, pc)
            elif op in ("cbz", "cbnz", "tbz", "tbnz"):
                condition = self.value(fields[0])
                if op.startswith("tb"):
                    condition &= 1 << self.value(fields[1])
                if bool(condition) == op.endswith("nz"):
                    next_pc = self.branch(args)
            elif op in ("ldr", "ldur", "ldp", "str", "stur", "stp", "ldrh", "strh"):
                self.transfer(op, args)
            elif op in ("add", "sub", "subs", "orr", "and", "lsl"):
                dest, left, *right = fields
                a, b = self.value(left), self.operands(right)
                if op == "subs":
                    self.subtract_flags(a, b, left.startswith("w"))
                self.assign(dest, {"add": a+b, "sub": a-b, "subs": a-b, "orr": a|b,
                                   "and": a&b, "lsl": a << (b&63)}[op])
            elif op == "cmp":
                self.subtract_flags(self.value(fields[0]), self.operands(fields[1:]), fields[0].startswith("w"))
            elif op == "cset":
                self.assign(fields[0], int(self.condition(fields[1])))
            elif op in ("mov", "uxtb"):
                value = self.raw(fields[1])
                self.save(fields[0], value & 255 if op == "uxtb" else value)
            elif op == "fmov" and all(reg.startswith("d") for reg in fields):
                dest, source = fields
                self.save(dest, self.raw(source) & ((1 << 64) - 1))
            elif op == "movk":
                dest, word, shift = fields
                n = self.value(shift.split()[1])
                self.assign(dest, (self.value(dest) & ~(65535 << n)) | (self.value(word) << n))
            elif "." in op:
                self.vector(op, fields)
            else:
                assert op in ("pacibsp", "autibsp", "nop"), (hex(pc), op, args)
            pc = next_pc
        else:
            raise AssertionError("window leaf did not return")
        assert self.value("x0") == 0 and self.registers["sp"] == 0x900000
        return dict(instructions=sum(self.counts.values()), ops=self.counts,
                    packed_read_bytes=self.packed_reads, packed_write_bytes=self.packed_writes)


def arithmetic(asm, narrow):
    code = decode(asm)
    def active(ops):
        if narrow:
            return ops["add.8h"] and any(op.startswith("smull") for op in ops)
        return ops["mla.4s"]
    start, end, ops = min(
        (row for row in loops(code) if active(row[2])),
        key=lambda row: row[1]-row[0])
    return dict(first=start, last=end, instructions=sum(ops.values()), ops=ops,
                stack_operands=sum("[sp" in code[pc][1] for pc in range(start,end+4,4)))


def preflight(stem, parent):
    probes = read(Path(stem + "-probe-objects/results.json"))
    assert len(probes) == 30
    changed = {case for case, fact in probes.items() if fact["changed"]}
    assert changed == {"stencil3d/stock", "stencil3d/large"}, changed
    folder = Path(stem + "-proof")
    folder.mkdir(exist_ok=True)
    report = {}
    for case in sorted(changed):
        size = case.split("/")[1]
        paths = {"A": Path(parent+"-qualified",case,"original","entry.o"),
                 "B": Path(stem+"-probe-objects",case,"entry.o")}
        symbol, _ = leaf(paths["A"])
        values, coeff = inputs(case)
        output, boundary = expected_result(values, coeff, GEOMETRY[size])
        words, analysis, counts, packs = {}, {}, {}, {}
        for role, path in paths.items():
            asm = disassemble(path, symbol)
            (folder/(case.replace("/","-")+"-"+role+".asm")).write_text(asm)
            words[role] = live_words(asm)[1]
            analysis[role] = arithmetic(asm, role=="B")
            [packs[role]] = classify(asm, False, 4 if role=="A" else 2)
            trace = HalfwordTrace(asm, values, coeff)
            counts[role] = trace.run()
            assert trace.copy_read == boundary and trace.regions["output"][1] == output
            assert len(trace.result_writes) == len(values)
            assert all(count==1 or (role=="B" and count==2 and at not in boundary)
                       for at,count in trace.result_writes.items())
            counts[role]["groups"] = trace.visits[analysis[role]["first"]]
            assert counts[role]["groups"] > 0
            assert not analysis[role]["stack_operands"]
            if role=="B":
                assert trace.counts["add.8h"] and not trace.counts["mla.4s"]
        assert counts["B"]["packed_read_bytes"] < counts["A"]["packed_read_bytes"]
        print(case, {r:(counts[r]["instructions"],counts[r]["packed_read_bytes"],
                         counts[r]["packed_write_bytes"],analysis[r]["instructions"]) for r in "AB"}, flush=True)
        report[case] = dict(symbol=symbol, objects={r:digest(p) for r,p in paths.items()},
                            leaf_words=words, baseline=packs["A"], candidate=packs["B"],
                            arithmetic=analysis, counts=counts, output_sha256=sha256(output).hexdigest())
    write(folder / "emitted.json", report)


if __name__ == "__main__":
    stem, parent, *options = sys.argv[1:]
    if options:
        verify(stem)
    else:
        preflight(stem, parent)
