"""Trace the dependency tree of the common streamed padding branch."""
import re
from pathlib import Path

from audit_shared_sparse_tails import decode
from recover_workers import write

PAIR = re.compile(r"(x[0-9]+), (x[0-9]+), \[(x1|x2), #0x(20|30|40)\]")
OR = re.compile(r"(x[0-9]+), (x[0-9]+), (x[0-9]+)")


def leaves(tree):
    if isinstance(tree, str):
        return [tree]
    return [word for side in tree for word in leaves(side)]


def depths(tree, depth=0):
    if isinstance(tree, str):
        return {tree: depth}
    return {word: rank for side in tree for word, rank in depths(side, depth + 1).items()}


def guard(path):
    registers = {}
    for pc, (op, args) in decode(path.read_text()).items():
        if op == "ldp" and (pair := PAIR.fullmatch(args)):
            low, high, base, offset = pair.groups()
            step = int(offset, 16) // 8
            bank = "weights" if base == "x1" else "columns"
            registers[low] = f"{bank}/{step}"
            registers[high] = f"{bank}/{step+1}"
        if op == "orr" and (match := OR.fullmatch(args)):
            dst, a, b = match.groups()
            if a in registers and b in registers:
                registers[dst] = sorted((registers[a], registers[b]), key=lambda node: sorted(leaves(node)))
        if op == "cbnz":
            tested = args.split(", ")[0]
            if tested in registers and len(leaves(registers[tested])) == 12:
                tree = registers[tested]
                assert len(set(leaves(tree))) == 12
                return dict(branch=pc, tree=tree, depths=depths(tree))
    raise ValueError(f"Padding branch not found in {path}")


def main():
    records = {
        label: guard(Path(stem + "-proof", f"large-{role}-object.asm"))
        for label, stem, role in (
            ("baseline", "split-sparse-tail", "A"),
            ("reassociated", "split-sparse-tail", "B"),
            ("deferred", "deferred-sparse-tail", "B"),
        )
    }
    a, b, c = records.values()
    assert a["branch"] == b["branch"] == c["branch"]
    assert a["tree"] == c["tree"] and a["tree"] != b["tree"]
    for bank in ("columns", "weights"):
        for term in (8, 9):
            word = f"{bank}/{term}"
            assert c["depths"][word] + 1 == b["depths"][word]
    write(Path("deferred-sparse-tail-proof/streamed-guard.json"), records)
    print("All 12 raw words verified. The repaired guard removes one dependent OR on each latest-pair word.")


if __name__ == "__main__":
    main()
