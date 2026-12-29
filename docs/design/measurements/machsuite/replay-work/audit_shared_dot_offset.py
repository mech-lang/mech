"""Verify the common offset and the exact measured Backprop loop bytes."""
from argparse import ArgumentParser
from collections import Counter
from pathlib import Path
import re

from attribute_window import decode, loops
from audit_shared_right_lane_products import (
    check_dependencies, disassemble, machine_words, verify, verify_holdout,
)
from recover_workers import digest, read, write

LOAD = re.compile(r"q\d+, \[(x\d+)(?:, (x\d+))?\]$")
ADVANCE = re.compile(r"(x\d+), (x\d+), #0x10$")


def inspect(trial, parent):
    proof = Path(trial + "-proof")
    proof.mkdir()
    probes = read(Path(trial + "-probe-objects/results.json"))
    cases = {"backprop/" + size for size in ("small", "stock", "large")}
    assert len(probes) == 30
    assert {case for case, row in probes.items() if row["changed"]} == cases
    emitted = {}
    for case in sorted(cases):
        size = case.split("/")[1]
        emitted[case] = {}
        notes = {}
        for role, path in (
            ("A", Path(parent + "-qualified", case, "original", "entry.o")),
            ("B", Path(trial + "-probe-objects", case, "entry.o")),
        ):
            assembly = disassemble(path)
            (proof / (size + "-" + role + ".asm")).write_text(assembly)
            asm = decode(assembly)
            _, words = machine_words(assembly)
            arithmetic = Counter({"ldr": 5, "fmul.2d": 4, "uzp1.2d": 2, "uzp2.2d": 2,
                                  "fadd.2d": 4})
            schedules = (
                [Counter({"add": 2, "sub": 1, "cbnz": 1})] if role == "A"
                else [Counter({"add": 1, "cbnz": 1}), Counter({"adds": 1, "b.ne": 1})]
            )
            regions = [(lo, hi) for lo, hi, ops in loops(asm)
                       if any(ops == arithmetic + control for control in schedules)]
            assert len(regions) == 5, (case, role, regions)
            notes[role] = []
            for lo, hi in regions:
                check_dependencies(asm, lo, hi, "indexed")
                body = [asm[pc] for pc in range(lo, hi + 4, 4)]
                bases, indices = zip(*(LOAD.fullmatch(args).groups()
                                       for op, args in body if op == "ldr"))
                tracked = set()
                for op, args in body:
                    if op in ("add", "adds"):
                        dst, src = ADVANCE.fullmatch(args).groups()
                        assert dst == src
                        tracked.add(dst)
                if role == "A":
                    assert len(set(bases)) == 5, (bases, indices)
                    assert indices[0] is None and len(set(indices[1:])) == 1 and indices[1]
                    assert tracked == {bases[0], indices[1]}
                else:
                    # A register-offset load may put the index in either
                    # textual slot. The same moving register must reach all five.
                    [induction] = tracked
                    assert all(i and induction in (a, i) for a, i in zip(bases, indices)), (
                        case, hex(lo), tracked, bases, indices
                    )
                    assert len({i if a == induction else a for a, i in zip(bases, indices)}) == 5
                    if asm[hi][0] == "cbnz":
                        assert asm[hi][1].startswith(induction + ",")
                notes[role].append(dict(start=hex(lo), end=hex(hi), load_bases=bases,
                                        load_offsets=indices, pointer_updates=len(tracked),
                                        countdowns=sum(op == "sub" for op, _ in body)))
            emitted[case][role] = dict(
                object_sha256=digest(path), regions=regions,
                instruction_count=sum(arithmetic.values()) + sum(schedules[0].values()),
                words={pc: words[pc] for lo, hi in regions for pc in range(lo, hi + 4, 4)},
                index_proof=notes[role],
            )
        assert emitted[case]["B"]["object_sha256"] == probes[case]["sha256"]
        print(case, "five loops, 21 → 19 instructions, 2 → 1 pointer updates, 1 → 0 countdowns", flush=True)
        for role, row in notes.items():
            print(role, [loop["start"] for loop in row], flush=True)
    write(proof / "emitted.json", emitted)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("trial")
    cli.add_argument("parent")
    mode = cli.add_mutually_exclusive_group()
    mode.add_argument("--timed", action="store_true")
    mode.add_argument("--holdout", action="store_true")
    args = cli.parse_args()
    if args.holdout:
        verify_holdout(args.trial)
    elif args.timed:
        verify(args.trial)
    else:
        inspect(args.trial, args.parent)
