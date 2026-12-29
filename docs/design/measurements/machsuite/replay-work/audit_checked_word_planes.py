"""Check compact integer-window placement and reached lane-pack instructions."""
from argparse import ArgumentParser
from pathlib import Path
import re
import subprocess

from attribute_window import decode, loops
import audit_deinterleaved_halfword_packs as shared
from recover_workers import CLANG


def leaf(obj):
    nm = Path(CLANG).with_name("llvm-nm")
    symbols = subprocess.check_output([nm, "-n", obj], text=True)
    for name in re.findall(r"(?m)^[0-9a-f]+ [tT] (_\.Lfn\d+)$", symbols):
        asm = shared.disassemble(obj, name)
        words = decode(asm)
        if (any(op == "uzp1.8h" for op, _ in words.values())
                and any(op == "sqxtn.2s" for op, _ in words.values())):
            return name, asm
    raise ValueError(f"missing raw-word halfword packing in {obj}")


def classify(asm, word_planes):
    words = decode(asm)
    matches = []
    for first, last, histogram in loops(words):
        narrows = sum(n for op, n in histogram.items() if op.startswith("sqxtn"))
        halves = histogram.get("uzp1.8h", 0)
        lows = histogram.get("uzp1.4s", 0)
        if (word_planes and (narrows, halves, lows) == (0, 4, 8)
                or not word_planes and (narrows, halves, lows) == (24, 0, 0)):
            matches.append((first, last, histogram))
    first, last, histogram = min(matches, key=lambda row: row[1] - row[0])
    reached = [words[pc] for pc in range(first, last + 4, 4)]
    assert all("[sp" not in operands for _, operands in reached)
    return dict(first=first, last=last, instructions=len(reached), ops=histogram)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--previous")
    args = parser.parse_args()
    if args.previous:
        shared.leaf = leaf
        shared.classify = classify
        shared.preflight(args.stem, args.previous)
    else:
        shared.verify(args.stem)
