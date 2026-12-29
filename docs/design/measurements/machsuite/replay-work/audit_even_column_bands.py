"""Check the paired column schedules and the workers with which they were timed."""
from argparse import ArgumentParser
from collections import Counter
from pathlib import Path
import re

from attribute_window import decode
from audit_outlined_column_products import leaf_assembly
from audit_shared_right_lane_products import (
    check_dependencies, disassemble, identify, machine_words, observations, verify_holdout, verify_ratios,
)
from recover_workers import digest, read, write

SIZES = ("small", "stock", "large")
ROOTS = {f"backprop/{size}" for size in SIZES}
BASES = (0x10000, 0x20000, 0x30000)


def trace(assembly, rows, inner):
    start, _ = machine_words(assembly)
    instructions = decode(assembly)
    regs = dict(zip((f"x{i}" for i in range(5)), (*BASES, rows, inner), strict=True))
    registers_read = Counter()
    accesses = Counter()
    stores = Counter()
    counts = Counter()
    zero = None
    pc = 0

    def number(operand):
        if operand.startswith("#"):
            return int(operand[1:], 0)
        if operand == "xzr":
            return 0
        if operand.startswith("w"):
            return regs["x" + operand[1:]] & 0xffffffff
        return regs[operand]

    for _ in range(100_000):
        operation, raw = instructions[pc]
        operands = raw.split(" ;")[0].split(" <")[0].strip().split(", ")
        counts[operation] += 1
        step = pc + 4
        match operation:
            case "pacibsp" | "movi.16b" | "mov.16b" | "mov.d" | "dup.2d" | "uzp1.2d" | "uzp2.2d":
                pass
            case "retab":
                break
            case "mov":
                if operands[0] != "x29":
                    regs[operands[0]] = number(operands[1])
            case "lsr":
                dest, source, bits = operands
                regs[dest] = number(source) >> number(bits)
            case "add" | "sub" | "and":
                dest, source, operand, *shift = operands
                value = number(operand)
                if shift:
                    value <<= number(shift[0].removeprefix("lsl "))
                initial = number(source)
                regs[dest] = {"add": initial + value, "sub": initial - value, "and": initial & value}[operation]
            case "cmp":
                zero = number(operands[0]) == number(operands[1])
            case "ccmp":
                a, b, flags, cc = operands
                assert cc in ("eq", "ne") and zero is not None
                zero = (number(a) == number(b)) if zero == (cc == "eq") else bool(number(flags) & 4)
            case "b.eq" | "b.ne":
                assert zero is not None
                if zero == (operation == "b.eq"):
                    step = int(operands[0], 16) - start
            case "cbz" | "cbnz":
                if (number(operands[0]) == 0) == (operation == "cbz"):
                    step = int(operands[1], 16) - start
            case "tbz" | "tbnz":
                if (number(operands[0]) & (1 << number(operands[1])) == 0) == (operation == "tbz"):
                    step = int(operands[2], 16) - start
            case "b":
                step = int(operands[0], 16) - start
            case "ldr":
                dest, address = raw.strip().split(", ", 1)
                assert dest[0] in ("d", "q"), (operation, raw)
                [base, *offset] = address[1:-1].split(", ")
                byte = number(base) + (number(offset[0]) if offset else 0)
                references = range(byte, byte + (16 if dest[0] == "q" else 8), 8)
                accesses.update(references)
                registers_read[dest[0]] += 1
            case "ldp" | "stp":
                if "sp" in raw:
                    assert re.search(r"\bx29, x30,", raw), (operation, raw)
                else:
                    assert operation == "stp" and raw.startswith("q")
                    [_, _, address] = operands
                    base = number(address[1:-1])
                    stores.update(range(base, base + 32, 8))
            case "fmul.2d" | "fadd.2d":
                pass
            case _:
                raise ValueError((operation, raw))
        pc = step
    else:
        raise AssertionError("nonterminating emitted path")
    left, right, output = BASES
    expected = Counter(range(left, left + rows * inner * 8, 8))
    expected.update({p: rows // 4 for p in range(right, right + inner * 8, 8)})
    assert accesses == expected and stores == Counter(range(output, output + rows * 8, 8))
    assert counts["fmul.2d"] == counts["fadd.2d"] == rows * inner // 2
    return dict(instructions=sum(counts.values()), branches=sum(
                    value for op, value in counts.items()
                    if op == "b" or op.startswith(("b.", "cb", "tb"))),
                extent_tests=sum(counts[op] for op in ("cbz", "tbz", "tbnz", "b.eq", "b.ne")),
                reads=dict(registers_read), packs=rows // 4,
                multiply_count=2 * counts["fmul.2d"], addition_count=2 * counts["fadd.2d"])


def inspect(parent, trial):
    output = Path(trial + "-proof")
    output.mkdir(exist_ok=True)
    probe = read(Path(trial + "-probe-objects/results.json"))
    assert {case for case, result in probe.items() if result["changed"]} == ROOTS
    assert len(probe) == 30
    evidence = {}
    for case in sorted(ROOTS):
        roles = {"A": Path(parent + "-qualified", case, "original", "entry.o"),
                 "B": Path(trial + "-probe-objects", case, "entry.o")}
        size = case.split("/")[-1]
        meta = {role: read(file.with_name("entry.metadata.json")) for role, file in roles.items()}
        assert all(info["object_sha256"] == digest(roles[role]) for role, info in meta.items())
        roots = {role: machine_words(disassemble(binary))[1] for role, binary in roles.items()}
        count = meta["A"]["code_bytes"]
        assert meta["B"]["code_bytes"] == count
        assert all(roots["A"][offset] == roots["B"][offset] for offset in range(0, count, 4))
        values = {}
        for role, binary in roles.items():
            assembly = leaf_assembly(binary)
            (output / f"{size}-{role}-leaf.asm").write_text(assembly)
            leaf = decode(assembly)
            bodies = identify(leaf)
            assert len(bodies) == (1 if role == "A" else 2)
            for loop in bodies:
                check_dependencies(leaf, *loop, "indexed")
            _, words = machine_words(assembly)
            length = meta[role]["column_product_leaf"]["code_bytes"]
            shapes = [(4, 0), (4, 1), (4, 2), (8, 17), (64, 3), (64, 13), (64, 64)]
            values[role] = dict(leaf_bytes=length, frame=meta[role]["column_product_leaf"]["stack_bytes"],
                                words={pc: word for pc, word in words.items() if pc < length},
                                main_dots=bodies, object=digest(binary),
                                paths={f"{rows}x{inner}": trace(assembly, rows, inner) for rows, inner in shapes})
        base, new = values.values()
        assert new["paths"]["64x64"]["instructions"] < base["paths"]["64x64"]["instructions"]
        assert new["paths"]["64x64"]["extent_tests"] < base["paths"]["64x64"]["extent_tests"]
        evidence[case] = dict(root_bytes=count, root_frame=meta["A"]["stack_bytes"], **values)
        print(case, {shape: [before["instructions"], new["paths"][shape]["instructions"]]
                     for shape, before in base["paths"].items()}, flush=True)
    write(output / "emitted.json", evidence)


def audit_words(group, expected):
    if expected is not None:
        assert group["A"]["entry_address"] == group["B"]["entry_address"]
    result = {}
    for role, artifact in group.items():
        binary = Path(artifact["path"], artifact["binary"])
        assert digest(binary) == artifact["binary_sha256"]
        if role == "C" or expected is None:
            continue
        assert digest(binary.with_name("entry.o")) == expected[role]["object"]
        assembly = leaf_assembly(binary)
        start, words = machine_words(assembly)
        assert all(words[int(pc)] == word for pc, word in expected[role]["words"].items())
        code = decode(disassemble(binary))
        calls = [pc for pc, (op, operands) in code.items() if op == "bl"
                 and int(operands.split()[0], 16) == start]
        assert len(calls) == 4
        result[role] = dict(leaf=hex(start), calls=calls, words=len(expected[role]["words"]))
    return result


def audit_time(trial):
    matched = Path(trial + "-matched")
    proof = Path(trial + "-proof")
    model = read(proof / "emitted.json")
    plan = read(matched / "plan.json")
    data = read(matched / "results.json")
    assert data["plan_sha256"] == digest(matched / "plan.json")
    raw = data.get("observation_sha256") or data["observations_sha256"]
    assert raw == digest(matched / "observations.jsonl")
    receipt = {}
    for (lane, case), series in observations(matched, plan).items():
        actors = plan["actors"][lane][case]
        split = model.get(case)
        verify_ratios(series, data[lane]["cases"][case])
        changed = actors["A"]["binary_sha256"] != actors["B"]["binary_sha256"]
        assert (split is not None) == changed
        words = audit_words(actors, split)
        if words:
            receipt[lane + "/" + case] = words
    assert len(receipt) == 6
    alternates = {}
    for size in SIZES:
        case = f"backprop/{size}"
        folder = Path(trial + "-placement-" + size)
        plan = read(folder / "plan.json")
        data = read(folder / "results.json")
        assert data["plan_sha256"] == digest(folder / "plan.json")
        assert data["observations_sha256"] == digest(folder / "observations.jsonl")
        for (lane, pad), series in observations(folder, plan, placement=True).items():
            offset = f"{pad:04x}"
            group = plan["actors"][lane + "/" + offset]
            assert group["A"]["entry_address"] % 0x4000 == pad
            verify_ratios(series, data[lane]["placement"][offset])
            alternates[case + "/" + lane + "/" + offset] = audit_words(group, model[case])
    assert len(alternates) == 12
    write(proof / "timed.json", dict(primary=receipt, alternates=alternates))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("trial")
    parser.add_argument("--parent")
    parser.add_argument("--holdout", action="store_true")
    args = parser.parse_args()
    if args.parent:
        inspect(args.parent, args.trial)
    elif args.holdout:
        verify_holdout(args.trial)
    else:
        audit_time(args.trial)
