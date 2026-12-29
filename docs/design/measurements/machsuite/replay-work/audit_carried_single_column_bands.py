"""Audit the carried single-column loop and packed output against the published compiler."""
from argparse import ArgumentParser
from collections import Counter
from pathlib import Path
import re

from attribute_window import decode, loops
from audit_shared_right_lane_products import (
    check_dependencies, disassemble, identify, machine_words, verify, verify_holdout,
)
from recover_workers import digest, read, write

PAIR = re.compile(r"q\d+, q\d+, \[(x\d+)\]$")
BRANCH = re.compile(r"(x\d+), 0x[0-9a-f]+ <_mech_compact_closed_v2\+0x([0-9a-f]+)>$")


def count_band(asm, lo, hi):
    limit = hi + 128
    [store_pc] = [pc for pc in range(hi + 4, limit, 4)
                  if asm[pc][0] == "stp" and PAIR.fullmatch(asm[pc][1])][:1]
    destination = PAIR.fullmatch(asm[store_pc][1])[1]
    for pc in range(store_pc + 4, store_pc + 40, 4):
        op, args = asm[pc]
        if op == "cbnz" and (branch := BRANCH.fullmatch(args)):
            backedge = int(branch[2], 16)
            if backedge < lo:
                break
    else:
        raise AssertionError((hex(lo), "expected a carried quartet backedge"))
    between = [asm[i] for i in range(store_pc, pc + 4, 4)]
    assert ("add", f"{destination}, {destination}, #0x20") in between
    assert ("sub", f"{branch[1]}, {branch[1]}, #0x1") in between
    assert any(op == "add" and args.endswith("lsl #3") for op, args in between)
    assert not any(op in ("mul", "madd", "udiv", "cmp") for op, args in between)
    prefix = [(addr, *asm[addr]) for addr in range(backedge, lo, 4)]
    assert not any(op in ("mul", "madd", "udiv", "cmp") for _, op, _ in prefix)
    return dict(loop=hex(lo), address=hex(backedge), store=hex(store_pc),
                before_dot=prefix, instructions=[(i, *asm[i]) for i in range(store_pc, pc + 4, 4)])


def inspect(trial, parent, reference):
    proof = Path(trial + "-proof")
    proof.mkdir(exist_ok=True)
    probes = read(Path(trial + "-probe-objects/results.json"))
    published = read(reference)
    changed = {case for case, row in probes.items() if row["changed"]}
    assert len(probes) == 30 and changed == set(published)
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
            regular = identify(asm)
            groups = []
            regions = regular
            extra = []
            if role == "B":
                expectations = Counter(asm[i][0] for i in range(regular[0][0], regular[0][1]+4, 4))
                expectations["ldr"] += 1
                extra = [(lo, hi) for lo, hi, ops in loops(asm) if ops == expectations]
                regions = sorted(regular + extra)
                assert len(extra) == 1 and len(regular) == 4
                for lo, hi in regions:
                    check_dependencies(asm, lo, hi, "indexed", int((lo, hi) in extra))
                    groups.append(count_band(asm, lo, hi))
            else:
                assert len(regions) == 5
                for lo, hi in regions:
                    check_dependencies(asm, lo, hi, "indexed")
                for old in parent_receipt["groups"]:
                    assert all(words[int(pc, 16)] == word for pc, word in old["linked_words"].items())
                    groups.append(dict(loop=old["loop"], instructions=old["instructions"]))
            covered = {pc for lo, hi in regions for pc in range(lo, hi + 4, 4)}
            covered.update(pc for g in groups for pc, _, _ in g["instructions"] + g.get("before_dot", []))
            receipts[case][role] = dict(
                object_sha256=digest(source), regions=regions, groups=groups,
                words={pc: words[pc] for pc in sorted(covered)},
                spilled_loops=[hex(lo) for lo, _ in extra],
            )
        assert receipts[case]["A"]["object_sha256"] == parent_receipt["object_sha256"]
        assert receipts[case]["B"]["object_sha256"] == probes[case]["sha256"]
        print(case, "five paired-store quartet loops with carried input/output cursors", flush=True)
        print("candidate loops with an added stack reload", receipts[case]["B"]["spilled_loops"], flush=True)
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
