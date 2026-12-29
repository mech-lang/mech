"""Verify sampled merge instructions against the frozen timed objects."""
from pathlib import Path
import re
import subprocess
import sys

from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write


def words(text):
    items = re.findall(r"(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+(\S+)", text)
    base = int(items[0][0], 16)
    stop = max(i for i, (_, _, op) in enumerate(items) if op.startswith("ret")) + 1
    return base, {int(address, 16) - base: (int(raw, 16), op) for address, raw, op in items[:stop]}


def signed(raw, bits):
    return raw - (1 << bits) if raw >> (bits - 1) else raw


def indirect_symbols(binary):
    output = subprocess.check_output([OBJDUMP, "--macho", "--indirect-symbols", binary], text=True)
    return {int(address, 16): name
            for address, name in re.findall(r"(?m)^(0x[0-9a-f]+)\s+\d+\s+(\S+)", output)}


def c_relocation(base, instructions, pc, imports):
    insn, op = instructions[pc]
    if op == "bl":
        target = base + pc + signed(insn & 0x3ffffff, 26) * 4
    else:
        assert op == "adrp"
        imm = ((insn >> 5) & 0x7ffff) * 4 + ((insn >> 29) & 3)
        page = ((base + pc) & ~4095) + signed(imm, 21) * 4096
        load, mnemonic = instructions[pc + 4]
        assert mnemonic == "ldr" and (load & 0xffc00000) == 0xf9400000
        assert (load >> 5) & 31 == insn & 31
        target = page + ((load >> 10) & 0xfff) * 8
    return imports[target]


[stem] = sys.argv[1:]
profile = Path(stem + "-merge-profile")
plan = read(Path(stem + "-matched/plan.json"))
measurements = read(profile / "results.json")
proof = {}
for size, result in measurements.items():
    case = "merge/" + size
    folder = profile / size
    summary = {}
    for name, role, symbol, filename in (
        ("mech", "B", "mech_compact_closed_v2", "mech-entry.asm"),
        ("clang", "C", "ms_mergesort", "c-profile.asm"),
    ):
        actor = plan["actors"]["entry"][case][role]
        timed = Path(actor["path"], actor["binary"])
        assert digest(timed) == actor["binary_sha256"]
        if role == "B":
            assert digest(folder / "entry.o") == digest(timed.with_name("entry.o"))
        text = subprocess.check_output([OBJDUMP, "-d", "--disassemble-symbols=_" + symbol, timed], text=True)
        frozen_base, frozen = words(text)
        sampled_base, sampled = words((folder / filename).read_text())
        assert frozen.keys() == sampled.keys(), (size, name)
        assert all(op == sampled[pc][1] for pc, (_, op) in frozen.items())
        moved = {pc for pc in frozen if frozen[pc] != sampled[pc]}
        masks = {"bl": 0xfc000000, "adrp": 0x9f00001f, "adr": 0x9f00001f,
                 "ldr": 0xffc003ff, "add": 0xffc003ff}
        for pc in moved:
            a, op = frozen[pc]
            b, _ = sampled[pc]
            assert a & masks[op] == b & masks[op], (size, role, pc)
        bound_symbols = {}
        if role == "C":
            imports = indirect_symbols(timed)
            sampled_imports = indirect_symbols(folder / "c-profile")
            for pc in moved:
                a = c_relocation(frozen_base, frozen, pc, imports)
                b = c_relocation(sampled_base, sampled, pc, sampled_imports)
                assert a == b, (size, pc, a, b)
                bound_symbols[pc] = a
        period_samples = {}
        for period in (173, 277):
            log = (folder / f"{name}-{period}.samples").read_text()
            counts = {int(pc): int(n) for n, pc in re.findall(r"(?m)^1 (\d+) (\d+) ", log)}
            period_samples[period] = dict(
                entry=sum(n for pc, n in counts.items() if pc in sampled),
                matched_words=sum(n for pc, n in counts.items() if pc in sampled and pc not in moved),
            )
        summary[name] = dict(total_words=len(frozen), matching_words=len(frozen) - len(moved),
                             relocation_offsets=sorted(moved), bound_symbols=bound_symbols,
                             samples=period_samples)
    proof[size] = summary
    print(size, {name: (d["matching_words"], d["total_words"]) for name, d in summary.items()}, flush=True)
write(profile / "timed-word-audit.json", proof)
