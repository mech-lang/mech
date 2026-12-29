"""Audit packed publication and the complete counted dot loops in both compilers."""
from argparse import ArgumentParser
from pathlib import Path
import re

from attribute_window import decode
from audit_shared_right_lane_products import (
    check_dependencies, disassemble, identify, machine_words, verify, verify_holdout,
)
from recover_workers import digest, read, write

SCALAR_OUTPUT = ("str", "mov", "add", "str", "add", "str", "mov", "add", "str")
PAIR_DESTINATION = re.compile(r"(x\d+), x\d+, x\d+, lsl #3$")
PAIR_STORE = re.compile(r"q(\d+), q(\d+), \[(x\d+)\]$")


def packed_store(asm, end):
    address_pc = end + 4
    op, args = asm[address_pc]
    if op != "add" or not (destination := PAIR_DESTINATION.fullmatch(args)):
        return None
    store_pc = address_pc + 4
    op, args = asm[store_pc]
    if op != "stp" or not (store := PAIR_STORE.fullmatch(args)):
        return None
    assert destination[1] == store[3]
    return [address_pc, store_pc]


def inspect(trial, parent, reference):
    proof = Path(trial + "-proof")
    proof.mkdir(exist_ok=True)
    probes = read(Path(trial + "-probe-objects/results.json"))
    published = read(reference)
    assert len(probes) == 30
    assert {case for case, row in probes.items() if row["changed"]} == set(published)
    receipts = {}
    for case, parent_receipt in published.items():
        size = case.split("/")[1]
        receipts[case] = {}
        for role, source in (
            ("A", Path(parent + "-qualified", case, "original", "entry.o")),
            ("B", Path(trial + "-probe-objects", case, "entry.o")),
        ):
            assembly = disassemble(source)
            (proof / (size + "-" + role + ".asm")).write_text(assembly)
            asm = decode(assembly)
            _, words = machine_words(assembly)
            regions = identify(asm)
            assert len(regions) == 5, (case, role, regions)
            groups = []
            for lo, hi in regions:
                check_dependencies(asm, lo, hi, "indexed")
                if role == "A":
                    output = list(range(hi + 4, hi + 40, 4))
                    if tuple(asm[pc][0] for pc in output) != SCALAR_OUTPUT:
                        continue
                    [prior] = [group for group in parent_receipt["groups"] if group["loop"] == hex(lo)]
                    assert all(words[pc] == prior["linked_words"][hex(pc)] for pc in output)
                else:
                    output = packed_store(asm, hi)
                    if not output:
                        continue
                    # The sum registers reaching the two adjacent stores
                    # are the completed four-row accumulators.
                    completed = [asm[pc][1].split(",")[0][1:] for pc in range(lo, hi + 4, 4)
                                 if asm[pc][0] == "fadd.2d"][1::2]
                    assert completed == list(PAIR_STORE.fullmatch(asm[output[-1]][1]).groups()[:2])
                groups.append(dict(loop=hex(lo), instructions=[(pc, *asm[pc]) for pc in output]))
            assert len(groups) == 3, (case, role, groups)
            covered = {pc for lo, hi in regions for pc in range(lo, hi + 4, 4)}
            covered.update(pc for group in groups for pc, _, _ in group["instructions"])
            receipts[case][role] = dict(object_sha256=digest(source), regions=regions,
                                        groups=groups, words={pc: words[pc] for pc in sorted(covered)})
        assert receipts[case]["A"]["object_sha256"] == parent_receipt["object_sha256"]
        assert receipts[case]["B"]["object_sha256"] == probes[case]["sha256"]
        print(case, "three output sequences: 9 → 2 instructions; five 21-instruction dots", flush=True)
        print("A", [g["loop"] for g in receipts[case]["A"]["groups"]], flush=True)
        print("B", [g["loop"] for g in receipts[case]["B"]["groups"]], flush=True)
    write(proof / "emitted.json", receipts)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("trial")
    cli.add_argument("parent")
    cli.add_argument("--reference", type=Path)
    cli.add_argument("--timed", action="store_true")
    cli.add_argument("--holdout", action="store_true")
    args = cli.parse_args()
    if args.holdout:
        verify_holdout(args.trial)
    elif args.timed:
        verify(args.trial)
    else:
        inspect(args.trial, args.parent, args.reference)
