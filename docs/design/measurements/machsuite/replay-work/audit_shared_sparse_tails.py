"""Trace the integer control and memory accesses of the exact sparse row leaves."""
from argparse import ArgumentParser
from collections import Counter
from pathlib import Path
import re
import struct
import subprocess

from attribute_window import decode, loops
from audit_shared_right_lane_products import machine_words, observations, verify_ratios
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write


SYMBOL = "_.Lfn6"
SIZES = ("small", "stock", "large")
LANES = ("whole", "entry")
MASK = (1 << 64) - 1


def disassemble(binary):
    return subprocess.check_output([OBJDUMP, "-d", "--disassemble-symbols=" + SYMBOL, binary], text=True)


def leaf(asm):
    start, words = machine_words(asm)
    stop = max(pc for pc, (op, _) in decode(asm).items() if op.startswith("ret"))
    return start, {pc: word for pc, word in words.items() if pc <= stop}

def paired_key_guard(asm):
    code = decode(asm)
    [pc] = [pc for pc, (op, _) in code.items() if op == "b.hs"
            and all(code.get(pc - 4 * i, ("", ""))[0] == "ccmp" for i in (1, 2, 3))
            and code[pc - 16][0] == "cmp"]
    return pc


def fixture(path):
    values = read(path)
    names = ("output", "weights", "columns", "vector", "offsets")
    rows = len(values["offsets"]["values"]) - 1
    arrays = {"output": [None] * rows}
    for name in names[1:]:
        data = values[name]
        arrays[name] = [struct.unpack("<Q", struct.pack("<d", word))[0]
                        for word in data["values"]] if data["element"] == "f64" else data["values"]
    regions = [(name, 0x100000 * (i + 1), arrays[name]) for i, name in enumerate(names)]
    terms = sum(high - low for low, high in zip(arrays["offsets"], arrays["offsets"][1:]))
    assert terms == len(arrays["columns"]) == len(arrays["weights"])
    return regions, rows, terms


class Trace:
    def __init__(self, asm, regions):
        self.asm = decode(asm)
        self.base, self.text_words = leaf(asm)
        self.registers = {f"x{i}": 0 for i in range(32)}
        for i, (_, start, _) in enumerate(regions):
            self.registers[f"x{i}"] = start
        self.registers["sp"] = 0x900000
        self.regions = regions
        self.flags = 0
        self.stack = {}
        self.counts = Counter()
        self.visits = Counter()
        self.access = Counter()
        self.written = Counter()

    def value(self, operand):
        if operand.startswith("#"):
            return int(operand[1:], 0)
        if operand in ("wzr", "xzr"):
            return 0
        if operand.startswith("w"):
            return self.registers["x" + operand[1:]] & 0xffffffff
        return self.registers[operand]

    def assign(self, name, value):
        if name in ("xzr", "wzr"):
            return
        if name.startswith("w"):
            name = "x" + name[1:]
            value &= 0xffffffff
        assert name in self.registers, name
        self.registers[name] = value & MASK

    def operands(self, items):
        assert len(items) in (1, 2)
        value = self.value(items[0])
        if len(items) == 2:
            shift, count = items[1].split()
            assert shift == "lsl", items
            value <<= self.value(count)
        return value

    def subtract_flags(self, a, b, is32):
        bits = 32 if is32 else 64
        mask = (1 << bits) - 1
        top = 1 << (bits - 1)
        a, b = a & mask, b & mask
        result = (a - b) & mask
        self.flags = (8 if result & top else 0) | (4 if not result else 0) | (2 if a >= b else 0)
        if (a ^ b) & (a ^ result) & top:
            self.flags |= 1

    def condition(self, cc):
        n, z, c, v = (bool(self.flags & flag) for flag in (8, 4, 2, 1))
        return {"eq": z, "ne": not z, "hs": c, "lo": not c, "cs": c, "cc": not c,
                "mi": n, "pl": not n, "vs": v, "vc": not v, "ls": z or not c, "hi": c and not z,
                "lt": n != v, "ge": n == v, "gt": not z and n == v, "le": z or n != v,
                "al": True}[cc]

    def memory(self, op, args):
        match = re.fullmatch(r"([^\[]+), \[([^\]]+)\](!|, #[-\dxabcdef]+)?", args)
        assert match, (op, args)
        dst, addr, update = match.groups()
        base, *rest = addr.split(", ")
        offset = self.operands(rest) if rest else 0
        ptr = (self.value(base) + offset) & MASK
        if update == "!":
            self.assign(base, ptr)
        for reg in dst.split(", "):
            width = 16 if reg.startswith("q") else 4 if reg.startswith(("w", "s")) else 8
            if base == "sp":
                self.access["stack"] += 1
                if reg.startswith(("x", "w")):
                    if op.startswith("ld"):
                        self.assign(reg, self.stack[ptr])
                    else:
                        self.stack[ptr] = self.value(reg)
            else:
                [(name, start, words)] = [(name, start, words) for name, start, words in self.regions
                                          if start <= ptr and ptr + width <= start + len(words) * 8]
                assert ptr % 8 == 0, (op, args)
                index = (ptr - start) // 8
                self.access[name] += width // 8
                if op.startswith("ld"):
                    if reg.startswith(("x", "w")):
                        self.assign(reg, words[index])
                    assert name != "output"
                else:
                    assert name == "output"
                    self.written.update(range(index, index + width // 8))
            ptr += width
        if update and update != "!":
            self.assign(base, self.value(base) + self.value(update[2:]))

    def branch(self, args):
        return int(args.rsplit(", ", 1)[-1].split()[0], 16) - self.base

    def run(self, rows, terms, prevalidated=False):
        if prevalidated:
            banks = {name: words for name, _, words in self.regions}
            assert all(0 <= word <= len(banks["columns"]) for word in banks["offsets"])
            assert all(0 <= word < len(banks["vector"]) for word in banks["columns"])
        pc = 0
        while True:
            assert sum(self.visits.values()) < 1000000
            op, args = self.asm[pc]
            args = args.split(";", 1)[0].strip()
            self.counts[op] += 1
            self.visits[pc] += 1
            if op.startswith("ret"):
                break
            next_pc = pc + 4
            parts = args.split(", ")
            if op == "b" or (op.startswith("b.") and self.condition(op[2:])):
                next_pc = self.branch(args)
            elif op == "adr":
                self.assign(parts[0], self.branch(args) + self.base)
            elif op == "ldrsw":
                match = re.fullmatch(r"(x\d+), \[(x\d+), (w\d+), uxtw #2\]", args)
                assert match, args
                reg, base, index = match.groups()
                at = self.value(base) - self.base + 4 * self.value(index)
                word = int(self.text_words[at], 16)
                self.assign(reg, word if word < 1 << 31 else word - (1 << 32))
            elif op == "br":
                next_pc = self.value(parts[0]) - self.base
            elif op in ("cbz", "cbnz"):
                if bool(self.value(parts[0])) == (op == "cbnz"):
                    next_pc = self.branch(args)
            elif op in ("tbz", "tbnz"):
                bit = (self.value(parts[0]) >> self.value(parts[1])) & 1
                if bool(bit) == (op == "tbnz"):
                    next_pc = self.branch(args)
            elif op in ("ldr", "ldur", "ldp", "str", "stur", "stp"):
                self.memory(op, args)
            elif op in ("add", "sub", "subs", "and", "orr", "eor", "lsl", "lsr"):
                reg, left, *right = parts
                a, b = self.value(left), self.operands(right)
                if op == "add":
                    value = a + b
                elif op in ("sub", "subs"):
                    value = a - b
                    if op == "subs":
                        self.subtract_flags(a, b, left.startswith("w"))
                elif op in ("lsl", "lsr"):
                    value = a << b if op == "lsl" else a >> b
                else:
                    value = {"and": a & b, "orr": a | b, "eor": a ^ b}[op]
                self.assign(reg, value)
            elif op == "cmp":
                self.subtract_flags(self.value(parts[0]), self.operands(parts[1:]), parts[0].startswith("w"))
            elif op == "ccmp":
                a, b, nzcv, cc = parts
                if self.condition(cc):
                    self.subtract_flags(self.value(a), self.value(b), a.startswith("w"))
                else:
                    self.flags = self.value(nzcv)
            elif op in ("csel", "csinc", "csinv"):
                reg, a, b, cc = parts
                value = self.value(a) if self.condition(cc) else self.value(b)
                if not self.condition(cc) and op != "csel":
                    value = value + 1 if op == "csinc" else ~value
                self.assign(reg, value)
            elif op == "cset":
                self.assign(parts[0], int(self.condition(parts[1])))
            elif prevalidated and op in ("mov.d", "mov") and parts[0].startswith(("x", "w")) and "[" in parts[1]:
                # Every vector-wide range predicate is false on this exact
                # initialized input, including the admitted scalar tails.
                self.assign(parts[0], 0)
            elif prevalidated and op in ("movi.2d", "movi.16b", "cmhi.2d", "cmhs.2d", "orr.16b", "umaxp.4s", "uxtb"):
                if op == "uxtb":
                    self.assign(parts[0], self.value(parts[1]) & 255)
            elif op == "mov" and parts[0].startswith(("x", "w", "sp")):
                self.assign(parts[0], self.value(parts[1]))
            elif op.startswith(("fadd", "fmul", "uzp", "zip", "mov.", "dup.", "b.")) or op in (
                    "pacibsp", "autibsp", "fmov", "mov", "nop"):
                # The numerical lanes do not feed this leaf's integer control.
                assert not parts[0].startswith(("x", "w")) or op.startswith("b."), (pc, op, args)
            else:
                raise ValueError((hex(pc), op, args))
            pc = next_pc
        assert self.value("x0") == 0
        assert self.written == Counter({i: 1 for i in range(rows)})
        assert self.access["weights"] == self.access["vector"] == terms
        assert self.access["columns"] == (2 if prevalidated else 1) * terms
        assert self.access["offsets"] >= (2 if prevalidated else 1) * (rows + 1)
        assert self.counts["fmul"] + 2 * self.counts["fmul.2d"] == terms
        assert self.counts["fadd"] + 2 * self.counts["fadd.2d"] == terms
        assert not any(op.startswith(("fmadd", "fmla")) for op in self.counts)
        inst = sum(self.counts.values())
        branches = sum(n for op, n in self.counts.items() if op.startswith(("b.", "cb", "tb")) or op in ("b", "br"))
        return dict(instructions=inst, ops=self.counts, access=self.access, branches=branches,
                    key_checks=sum(self.visits[pc] for pc, (op, args) in self.asm.items()
                                   if op.startswith("b.") and args.startswith(hex(self.base + self.decline()) + " ")),
                    paired_stores=sum(self.visits[pc] for pc, (op, args) in self.asm.items()
                                      if op == "str" and args.startswith("q")),
                    visits=self.visits)

    def decline(self):
        [fail] = [pc for pc, (op, args) in self.asm.items()
                  if op == "mov" and args.split(";", 1)[0].strip() == "x0, #0x1"]
        return fail


def preflight(parent, stem):
    proof = Path(stem + "-proof")
    proof.mkdir(exist_ok=True)
    probes = read(Path(stem + "-probe-objects/results.json"))
    changed = {k for k, v in probes.items() if v["changed"]}
    assert len(probes) == 30 and changed == {"spmv/" + size for size in SIZES}
    facts = {}
    for case in sorted(changed):
        regions, rows, terms = fixture(Path("cases", case, "typed-inputs.json"))
        a = Path(parent + "-qualified", case, "original", "entry.o")
        b = Path(stem + "-probe-objects", case, "entry.o")
        assert digest(b) == probes[case]["sha256"]
        result = {}
        for role, obj in (("A", a), ("B", b)):
            asm = disassemble(obj)
            name = case.replace("/", "-") + "-" + role + ".asm"
            (proof / name).write_text(asm)
            reached = Trace(asm, regions).run(rows, terms)
            shared = [first for first, last, counts in loops(decode(asm))
                      if counts["fmul.2d"] == counts["fadd.2d"] == 1 and
                      not counts["fmul"] and not counts["fadd"] and last - first < 120]
            result[role] = dict(object=digest(obj), words=leaf(asm)[1], counts=reached, shared=shared)
        assert not result["A"]["shared"] and result["B"]["shared"]
        prefix_positions = {
            role: paired_key_guard((proof / (case.replace("/", "-") + "-" + role + ".asm")).read_text())
            for role in ("A", "B")
        }
        facts[case] = dict(rows=rows, terms=terms, prefix=prefix_positions, **result)
        print(case, "reached", *(row["counts"]["instructions"] for row in result.values()),
              "branches", *(row["counts"]["branches"] for row in result.values()),
              "packed stores", *(row["counts"]["paired_stores"] for row in result.values()), flush=True)
    write(proof / "emitted.json", facts)


def actors_check(actors, facts):
    assert actors["A"]["entry_address"] == actors["B"]["entry_address"]
    item = {}
    for role, actor in actors.items():
        binary = Path(actor["path"], actor["binary"])
        assert digest(binary) == actor["binary_sha256"]
        if role == "C":
            continue
        assert digest(binary.with_name("entry.o")) == facts[role]["object"]
        start, words = leaf(disassemble(binary))
        assert words == {int(pc): value for pc, value in facts[role]["words"].items()}
        item[role] = {"leaf": hex(start), "words": len(words), "worker": actor["binary_sha256"],
                      "paired_prefix_guard": hex(start + facts["prefix"][role])}
    return dict(entry=hex(actors["A"]["entry_address"]), leaves=item)


def verify(stem):
    proof = Path(stem + "-proof")
    facts = read(proof / "emitted.json")
    match = Path(stem + "-matched")
    plan = read(match / "plan.json")
    results = read(match / "results.json")
    assert results["plan_sha256"] == digest(match / "plan.json")
    assert results["observation_sha256"] == digest(match / "observations.jsonl")
    primary = {}
    series = observations(match, plan)
    assert len(series) == 60
    for (lane, case), times in series.items():
        verify_ratios(times, results[lane]["cases"][case])
        actors = plan["actors"][lane][case]
        assert (actors["A"]["binary_sha256"] != actors["B"]["binary_sha256"]) == (case in facts)
        if case in facts:
            primary[lane + "/" + case] = actors_check(actors, facts[case])
        else:
            assert all(digest(Path(a["path"], a["binary"])) == a["binary_sha256"] for a in actors.values())
    assert {tuple(row) for row in plan["matched_entry_placements"]} == {
        (lane, case) for case in facts for lane in LANES
    }
    print(sum(map(len, series.values())), "primary triplets verified", flush=True)
    alternate = {}
    for size in SIZES:
        case = "spmv/" + size
        place = Path(stem + "-placement-" + size)
        p = read(place / "plan.json")
        v = read(place / "results.json")
        assert p["diagnostic_of_sha256"] == digest(match / "results.json")
        assert p["case"] == case and all(p[who] == results[who] for who in ("baseline", "candidate"))
        assert v["plan_sha256"] == digest(place / "plan.json")
        assert v["observations_sha256"] == digest(place / "observations.jsonl")
        group = observations(place, p, placement=True)
        assert set(group) == {(lane, pad) for lane in LANES for pad in (0x2e00, 0x2e80)}
        for (lane, pad), times in group.items():
            offset = f"{pad:04x}"
            actors = p["actors"][lane + "/" + offset]
            assert actors["C"] == plan["actors"][lane][case]["C"]
            assert actors["A"]["entry_address"] % 0x4000 == pad
            vals = v[lane]["placement"][offset]
            verify_ratios(times, vals)
            alternate[case + "/" + lane + "/" + offset] = dict(layout=actors_check(actors, facts[case]), ratios=vals)
        print(case, sum(map(len, group.values())), "alternate triplets verified", flush=True)
    write(proof / "timed.json", dict(primary=primary, alternate=alternate))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--previous")
    args = parser.parse_args()
    if args.previous:
        preflight(args.previous, args.stem)
    else:
        verify(args.stem)
