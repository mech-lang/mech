"""Trace the emitted ELLPACK leaves and verify every timed link and observation."""
from argparse import ArgumentParser
from collections import Counter, defaultdict
from math import isfinite
from pathlib import Path
import re
from struct import pack, unpack
from statistics import median

from audit_shared_right_lane_products import observations, verify_holdout, verify_ratios
from audit_shared_sparse_tails import MASK, Trace, disassemble, leaf
from recover_workers import digest, read, write

SIZES = ("small", "stock", "large")
LANES = ("whole", "entry")
NAMES = ("output", "weights", "columns", "vector")


def float_bits(value):
    return unpack("<Q", pack("<d", value))[0]


def as_float(bits):
    return unpack("<d", pack("<Q", bits))[0]


def input_data(case):
    fields = read(Path("cases", case, "typed-inputs.json"))
    arrays = {name: ([float_bits(x) for x in row["values"]] if row["element"] == "f64" else row["values"])
              for name, row in fields.items()}
    rows = len(arrays["vector"])
    width = len(arrays["weights"]) // rows
    assert len(arrays["weights"]) == len(arrays["columns"]) == rows * width
    assert all(0 <= key < rows for key in arrays["columns"])
    expected = []
    for row in range(rows):
        start = row * width
        total = 0.0
        for at in range(start, start + width):
            total += as_float(arrays["weights"][at]) * as_float(arrays["vector"][arrays["columns"][at]])
        assert isfinite(total)
        expected.append(float_bits(total))
    arrays["output"] = [None] * rows
    regions = [(name, 0x100000 * (i + 1), arrays[name]) for i, name in enumerate(NAMES)]
    return regions, expected, width


class FixedTrace(Trace):
    def __init__(self, assembly, regions, expected, width, batch):
        super().__init__(assembly, regions)
        self.vectors = [0] * 32
        self.expected, self.width, self.batch = expected, width, batch
        self.prefix = defaultdict(list)
        self.addressed = defaultdict(Counter)
        self.origins = {}
        self.distances = {}
        self.hint_addresses = []

    def assign(self, destination, bits):
        self.origins.pop(destination.replace("w", "x", 1), None)
        super().assign(destination, bits)

    def raw(self, field):
        if field.startswith(("x", "w", "#")) or field == "sp":
            return self.value(field)
        match = re.fullmatch(r"([dqv])([0-9]+)(?:\[([01])\])?", field)
        assert match, field
        kind, index, lane = match.groups()
        bits = self.vectors[int(index)]
        if lane:
            return bits >> (64 * int(lane)) & MASK
        return bits & MASK if kind == "d" else bits

    def save(self, field, bits):
        if field.startswith(("x", "w")) or field == "sp":
            self.assign(field, bits)
            return
        match = re.fullmatch(r"([dqv])([0-9]+)(?:\[([01])\])?", field)
        assert match, field
        kind, index, lane = match.groups()
        index = int(index)
        if lane:
            shift = 64 * int(lane)
            self.vectors[index] = (self.vectors[index] & ~(MASK << shift)) | ((bits & MASK) << shift)
        else:
            self.vectors[index] = bits & (MASK if kind == "d" else (1 << 128) - 1)

    def read_pointer(self, text):
        base, *rest = text.split(", ")
        return base, self.value(base) + (self.operands(rest) if rest else 0)

    def memory(self, op, args, pc):
        match = re.fullmatch(r"(.+?), \[([^\]]+)\](!|, #[-\dxabcdef]+)?", args)
        assert match, (op, args)
        names, address, update = match.groups()
        base, ptr = self.read_pointer(address)
        if update == "!":
            self.assign(base, ptr)
        for reg in names.split(", "):
            width = 16 if reg.startswith("q") else 4 if reg.startswith("w") else 8
            load = op.startswith("ld")
            if base == "sp":
                self.access["stack"] += 1
                if load:
                    self.save(reg, sum(self.stack[ptr + i] << (8 * i) for i in range(width)))
                else:
                    bits = self.raw(reg)
                    self.stack.update((ptr + i, bits >> (8 * i) & 255) for i in range(width))
            else:
                [(name, start, words)] = [(name, start, words) for name, start, words in self.regions
                                          if start <= ptr and ptr + width <= start + len(words) * 8]
                assert ptr % 8 == 0 and width % 8 == 0
                at = (ptr - start) // 8
                indices = range(at, at + width // 8)
                self.access[name] += len(indices)
                self.addressed[name].update(indices)
                if load:
                    if name == "output":
                        assert width == 8 and self.written[at] == 1
                        self.access["prefix_read"] += 1
                    self.save(reg, sum(words[i] << (64 * lane) for lane, i in enumerate(indices)))
                    if name == "columns":
                        for i in indices:
                            row, term = divmod(i, self.width)
                            if term < 2:
                                self.prefix[i].append((pc, row // self.batch * self.batch - len(self.written)))
                                assert width == 8 and reg.startswith("x")
                                self.origins[reg] = (i, self.steps)
                    if name == "vector":
                        fields = address.split(", ")
                        origin = self.origins.get(fields[1]) if len(fields) > 1 else None
                        if origin is not None:
                            key, loaded = origin
                            assert key not in self.distances, (pc, key)
                            self.distances[key] = self.steps - loaded
                else:
                    assert name == "output"
                    bits = self.raw(reg)
                    for lane, i in enumerate(indices):
                        words[i] = bits >> (64 * lane) & MASK
                        assert self.written[i] <= 1
                        self.access["prefix_replaced" if self.written[i] else "prefix_store"] += 1
                    self.written.update(indices)
            ptr += width
        if update and update != "!":
            self.assign(base, self.value(base) + self.value(update[2:]))

    @staticmethod
    def split(bits, step=64):
        return [(bits >> shift) & ((1 << step) - 1) for shift in range(0, 128, step)]

    def arithmetic(self, op, fields, pc):
        if op == "fcmp":
            a, b = (as_float(self.raw(field)) for field in fields)
            self.flags = 3 if a != a or b != b else 8 if a < b else 6 if a == b else 2
            return
        out, left, *right = fields
        a = self.raw(left)
        if op in ("fmov", "mov.d", "mov.16b"):
            result = a
        elif op == "dup.2d":
            result = a | (a << 64)
        else:
            assert len(right) == 1, (pc, op, fields)
            b = self.raw(right[0])
            if op == "orr.16b":
                result = a | b
            elif op == "umaxp.4s":
                pairs = (self.split(a, 32), self.split(b, 32))
                result = sum(max(x, y) << (32 * i) for i, (x, y) in
                             enumerate((vec[j], vec[j + 1]) for vec in pairs for j in (0, 2)))
            elif op.startswith(("zip", "uzp")):
                (a0, a1), (b0, b1) = self.split(a), self.split(b)
                x, y = {"zip1.2d": (a0, b0), "zip2.2d": (a1, b1),
                        "uzp1.2d": (a0, b0), "uzp2.2d": (a1, b1)}[op]
                # ZIP interleaves the lower or upper halves. With two lanes
                # its first and second forms coincide with UZP.
                result = x | (y << 64)
            elif op in ("fadd", "fadd.2d", "fmul", "fmul.2d"):
                a, b = self.split(a), self.split(b)
                lanes = (0, 1) if op.endswith(".2d") else (0,)
                if op.startswith("fadd"):
                    result = sum(float_bits(as_float(a[i]) + as_float(b[i])) << (64 * i) for i in lanes)
                else:
                    result = sum(float_bits(as_float(a[i]) * as_float(b[i])) << (64 * i) for i in lanes)
            else:
                raise ValueError((pc, op, fields))
        self.save(out, result)

    def run(self):
        pc = 0
        self.steps = 0
        while self.steps < 200_000:
            op, args = self.asm[pc]
            args = args.split(";", 1)[0].strip()
            fields = args.split(", ")
            self.visits[pc] += 1
            self.counts[op] += 1
            self.steps += 1
            if op.startswith("ret"):
                break
            step = pc + 4
            if op == "b" or op.startswith("b.") and self.condition(op[2:]):
                step = self.branch(args)
            elif op.startswith("b."):
                pass
            elif op in ("cbz", "cbnz", "tbz", "tbnz"):
                condition = self.value(fields[0])
                if op[0] == "t":
                    condition &= 1 << self.value(fields[1])
                if bool(condition) == op.endswith("nz"):
                    step = self.branch(args)
            elif op in ("ldr", "ldur", "ldp", "str", "stur", "stp"):
                self.memory(op, args, pc)
            elif op == "prfm":
                (_, address) = args.split("[", 1)
                _, pointer = self.read_pointer(address.removesuffix("]"))
                region, start = next(
                    (name, start) for name, start, words in self.regions
                    if name in ("weights", "columns") and start <= pointer < start + 8 * len(words))
                self.hint_addresses.append([region, pointer - start])
            elif op in ("add", "sub", "subs", "and", "orr", "eor", "lsl", "lsr"):
                reg, left, *right = fields
                a, b = self.value(left), self.operands(right)
                if op == "subs":
                    self.subtract_flags(a, b, left.startswith("w"))
                outcome = {"add": a + b, "sub": a - b, "subs": a - b, "and": a & b,
                           "orr": a | b, "eor": a ^ b, "lsl": a << (b % 64), "lsr": a >> (b % 64)}
                self.assign(reg, outcome[op])
            elif op == "cmp":
                self.subtract_flags(self.value(fields[0]), self.operands(fields[1:]), fields[0].startswith("w"))
            elif op == "tst":
                masked = self.value(fields[0]) & self.operands(fields[1:])
                sign = 1 << (31 if fields[0].startswith("w") else 63)
                self.flags = (8 if masked & sign else 0) | (4 if not masked else 0)
            elif op == "ccmp":
                a, b, nzcv, cc = fields
                if self.condition(cc):
                    self.subtract_flags(self.value(a), self.value(b), a.startswith("w"))
                else:
                    self.flags = self.value(nzcv)
            elif op in ("csel", "csinc", "csinv", "cset"):
                if op == "cset":
                    self.assign(fields[0], int(self.condition(fields[1])))
                else:
                    dest, a, c, cc = fields
                    yes = self.condition(cc)
                    bits = self.value(a if yes else c)
                    if not yes and op != "csel":
                        bits = bits + 1 if op == "csinc" else ~bits
                    self.assign(dest, bits)
            elif op in ("mov", "uxtb"):
                out, source = fields
                bits = self.raw(source)
                origin = self.origins.get(source) if op == "mov" else None
                self.save(out, bits if op == "mov" else bits & 255)
                if origin is not None:
                    assert out.startswith("x")
                    self.origins[out] = origin
            elif op == "msub":
                dest, a, c, base = fields
                self.assign(dest, self.value(base) - self.value(a)*self.value(c))
            elif op in ("rbit", "clz"):
                dest, source = fields
                n = self.value(source)
                self.assign(dest, int(f"{n:064b}"[::-1],2) if op=="rbit" else 64-n.bit_length())
            elif op in ("movi.16b", "mvn.16b", "and.16b", "bsl.16b", "shl.2d", "sub.2d", "cmeq.2d", "fcmeq.2d"):
                dest,x,*y=fields
                a=self.raw(x)
                c=self.raw(y[0]) if y else 0
                if op=="movi.16b":
                    assert a==0
                    bits=0
                elif op=="mvn.16b": bits=~a
                elif op=="and.16b": bits=a&c
                elif op=="bsl.16b": bits=(self.raw(dest)&a)|(~self.raw(dest)&c)
                else:
                    bits=0
                    for i,(v,w) in enumerate(zip(self.split(a),self.split(c))):
                        if op=="shl.2d": out=v<<c
                        elif op=="sub.2d": out=v-w
                        elif op=="cmeq.2d": out=MASK if v==w else 0
                        elif op=="fcmeq.2d": out=MASK if as_float(v)==as_float(w) else 0
                        else: raise ValueError(op)
                        bits|=(out&MASK)<<(64*i)
                self.save(dest,bits)
            elif op.startswith(("f", "zip", "uzp", "dup", "umaxp", "orr.", "mov.")):
                self.arithmetic(op, fields, pc)
            elif op not in ("pacibsp", "autibsp", "nop"):
                raise ValueError((hex(pc), op, args))
            pc = step
        else:
            raise AssertionError("nonterminating sparse leaf")
        assert self.value("x0") == 0 and self.registers["sp"] == 0x900000
        assert self.regions[0][2] == self.expected
        assert self.written.keys() == set(range(len(self.expected)))
        assert self.access["prefix_read"] == self.access["prefix_replaced"]
        assert set(self.prefix) == {row * self.width + term for row in range(len(self.expected)) for term in (0, 1)}
        assert all(len(events)==1 for events in self.prefix.values())
        prefix = Counter((pc, ahead) for events in self.prefix.values() for pc, ahead in events)
        assert self.distances.keys() == self.prefix.keys()
        return dict(instructions=self.steps, ops=self.counts, access=self.access,
                    hint_addresses=self.hint_addresses,
                    prefix_to_gather_median=median(self.distances.values()),
                    branches=sum(n for op,n in self.counts.items() if op=="b" or op.startswith(("b.", "cb", "tb"))),
                    prefix_advance={f"{pc:x}/{ahead}": n for (pc,ahead), n in prefix.items()},
                    early_prefix_words=sum(n for (_, ahead), n in prefix.items() if ahead > 0),
                    stack_sites={hex(pc): visits for pc, visits in self.visits.items() if "[sp" in self.asm[pc][1]},
                    read_ordinals={name: dict(counter) for name,counter in self.addressed.items() if name != "output"})


def audit_workers(group, proof):
    assert group["A"]["entry_address"] == group["B"]["entry_address"]
    result = {}
    for role, worker in group.items():
        binary = Path(worker["path"], worker["binary"])
        assert digest(binary) == worker["binary_sha256"]
        if role == "C":
            continue
        assert digest(binary.with_name("entry.o")) == proof[role]["object"]
        location, machine = leaf(disassemble(binary))
        assert machine == {int(pc): word for pc,word in proof[role]["words"].items()}
        result[role] = dict(leaf=hex(location), words=len(machine), worker=worker["binary_sha256"])
    return result


def verify(stem):
    proof = Path(stem + "-proof")
    emitted = read(proof / "emitted.json")
    main = Path(stem + "-matched")
    plan = read(main / "plan.json")
    data = read(main / "results.json")
    assert data["plan_sha256"] == digest(main / "plan.json")
    assert data["observation_sha256"] == digest(main / "observations.jsonl")
    main_words = {}
    for (lane, case), series in observations(main, plan).items():
        actors = plan["actors"][lane][case]
        verify_ratios(series, data[lane]["cases"][case])
        assert (actors["A"]["binary_sha256"] != actors["B"]["binary_sha256"]) == (case in emitted)
        if case in emitted:
            main_words[case + "/" + lane] = audit_workers(actors, emitted[case])
        else:
            assert all(digest(Path(v["path"], v["binary"])) == v["binary_sha256"] for v in actors.values())
    assert len(main_words) == len(emitted) * 2
    assert {tuple(x) for x in plan["matched_entry_placements"]} == {(lane, case) for case in emitted for lane in LANES}
    alternate = {}
    for case in emitted:
        size = case.split("/")[-1]
        folder = Path(stem + "-placement-" + size)
        placement = read(folder / "plan.json")
        reference = read(folder / "results.json")
        assert placement["diagnostic_of_sha256"] == digest(main / "results.json")
        assert reference["plan_sha256"] == digest(folder / "plan.json")
        assert reference["observations_sha256"] == digest(folder / "observations.jsonl")
        for (lane, pad), series in observations(folder, placement, placement=True).items():
            offset = f"{pad:04x}"
            actors = placement["actors"][lane + "/" + offset]
            assert actors["C"] == plan["actors"][lane][case]["C"]
            assert actors["A"]["entry_address"] % 0x4000 == pad
            verify_ratios(series, reference[lane]["placement"][offset])
            alternate[case + "/" + lane + "/" + offset] = audit_workers(actors, emitted[case])
    assert len(alternate) == len(emitted) * 4
    write(proof / "timed.json", dict(primary=main_words, alternates=alternate))
    print(f"2,880 primary and {192 * len(emitted):,} alternate triplets verified", flush=True)


def preflight(stem,parent):
    probes=Path(stem+"-probe-objects")
    role_manifest=read(probes/"results.json")
    changed={case for case,v in role_manifest.items() if v["changed"]}
    assert len(role_manifest)==30 and changed=={"ellpack/small","ellpack/stock"}
    folder=Path(stem+"-proof")
    folder.mkdir(exist_ok=True)
    result={}
    for case in sorted(changed):
        size=case.split("/")[-1]
        row={"symbol":"_.Lfn6","objects":{},"arithmetic":{},"leaf_words":{}}
        for role,obj in (("A",Path(parent+"-qualified",case,"original/entry.o")),("B",probes/case/"entry.o")):
            regions,expected,width=input_data(case)
            asm=disassemble(obj)
            (folder/f"{size}-{role}-object.asm").write_text(asm)
            trace=FixedTrace(asm,regions,expected,width,2)
            counts=trace.run()
            del counts["read_ordinals"]
            _,words=leaf(asm)
            gathers=[pc for pc in sorted(trace.visits) if trace.asm[pc][0]=="ldr" and
                     "[x3, " in trace.asm[pc][1] and "lsl #3" in trace.asm[pc][1]]
            start=gathers[0]
            assert trace.visits[start]==len(expected)//2
            row["objects"][role]=digest(obj)
            row["arithmetic"][role]={"first":start}
            row["leaf_words"][role]=words
            row[role]={"object":digest(obj),"words":words,"bytes":4*len(words),"counts":counts}
            print(case,role,counts["instructions"],counts["branches"],counts["access"],
                  counts["ops"]["mov.d"],counts["ops"]["umaxp.4s"],flush=True)
        a,b=[row[role]["counts"] for role in "AB"]
        paired=len(expected)&~1
        pending=sum(any(bank[i*width+j] for _,_,bank in regions[1:3] for j in range(4,width)) for i in range(paired))
        assert b["access"]["prefix_replaced"]==pending
        assert b["access"]["prefix_store"]==len(expected)
        assert b["ops"]["shl.2d"]==paired//2 and b["ops"]["rbit"]==pending
        assert a["hint_addresses"]==b["hint_addresses"]
        assert b["ops"]["umaxp.4s"]==len(expected)%2
        assert b["ops"]["mov.d"]==2*((paired+63)//64)+len(expected)%2
        row.update(rows=len(expected), deferred=pending, blocks=(paired+63)//64)
        result[case]=row
    write(folder/"emitted.json",result)
if __name__=="__main__":
    import sys
    if len(sys.argv)>2: preflight(*sys.argv[1:])
    else: verify(sys.argv[1])
