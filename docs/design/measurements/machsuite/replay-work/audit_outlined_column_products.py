"""Verify the private column leaf and the native callers used in matched timings."""
from argparse import ArgumentParser
from pathlib import Path
import subprocess

from attribute_window import decode, loops
from audit_shared_right_lane_products import (
    check_dependencies, disassemble, identify, machine_words, observations, verify_holdout, verify_ratios,
)
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

NAME = "mech_compact_column_product"
SIZES = ("small", "stock", "large")
LANES = ("whole", "entry")


def leaf_assembly(binary):
    return subprocess.check_output([OBJDUMP, "-d", "--disassemble-symbols=_" + NAME, binary], text=True)


def inspect(trial, parent):
    proof = Path(trial + "-proof")
    proof.mkdir(exist_ok=True)
    probes = read(Path(trial + "-probe-objects/results.json"))
    changed = {case for case, result in probes.items() if result["changed"]}
    assert len(probes) == 30 and changed == {"backprop/" + size for size in SIZES}, changed
    facts = {}
    for case in sorted(changed):
        size = case.split("/")[1]
        before = Path(parent + "-qualified", case, "original", "entry.o")
        after = Path(trial + "-probe-objects", case, "entry.o")
        a_root, b_root, b_leaf = disassemble(before), disassemble(after), leaf_assembly(after)
        for label, asm in (("A-root", a_root), ("B-root", b_root), ("B-leaf", b_leaf)):
            (proof / (size + "-" + label + ".asm")).write_text(asm)
        root = decode(a_root)
        regions = identify(root)
        assert len(regions) == 5, (case, regions)
        for lo, hi in regions:
            check_dependencies(root, lo, hi, "indexed")
        leaf = decode(b_leaf)
        [body] = identify(leaf)
        check_dependencies(leaf, *body, "indexed")
        assert len(leaf) > 21
        assert all(op != "bl" for op, _ in leaf.values())
        assert any(op == "stp" and args.startswith("q") for op, args in leaf.values())
        meta_a = read(before.with_name("entry.metadata.json"))
        meta_b = read(after.with_name("entry.metadata.json"))
        meta_leaf = meta_b["column_product_leaf"]
        assert meta_leaf["symbol"] == NAME
        assert len(meta_leaf["eligible_sites"]) >= 2
        assert digest(after) == meta_b["object_sha256"] == probes[case]["sha256"]
        a_words = machine_words(a_root)[1]
        b_words = machine_words(b_leaf)[1]
        facts[case] = dict(
            baseline_object_sha256=digest(before), candidate_object_sha256=digest(after),
            baseline_loops=regions,
            baseline_words={pc: a_words[pc] for lo, hi in regions for pc in range(lo, hi + 4, 4)},
            residual_inline_loops=identify(decode(b_root)),
            leaf_loop=body, leaf_words={pc: word for pc, word in b_words.items() if pc < meta_leaf["code_bytes"]},
            leaf=meta_leaf, root={
                "code_bytes": [meta_a["code_bytes"], meta_b["code_bytes"]],
                "stack_bytes": [meta_a["stack_bytes"], meta_b["stack_bytes"]],
            },
        )
        print(case, "root bytes", facts[case]["root"]["code_bytes"],
              "root frame", facts[case]["root"]["stack_bytes"],
              "leaf", meta_leaf, flush=True)
    write(proof / "emitted.json", facts)


def audit_words(actors, proof):
    assert actors["A"]["entry_address"] == actors["B"]["entry_address"]
    binaries = {}
    for role, actor in actors.items():
        binary = Path(actor["path"], actor["binary"])
        assert digest(binary) == actor["binary_sha256"]
        binaries[role] = binary
        if role != "C":
            key = "baseline_object_sha256" if role == "A" else "candidate_object_sha256"
            assert digest(Path(actor["path"], "entry.o")) == proof[key]
    start, a_words = machine_words(disassemble(binaries["A"]))
    assert start == actors["A"]["entry_address"]
    assert all(a_words[int(pc)] == word for pc, word in proof["baseline_words"].items())
    start, b_words = machine_words(leaf_assembly(binaries["B"]))
    assert all(b_words[int(pc)] == word for pc, word in proof["leaf_words"].items())
    # A direct branch-and-link from the timed entry proves this is the worker's
    # own leaf. Resolve the target rather than relying on object symbol names.
    wired = [
        (pc, operands)
        for pc, (op, operands) in decode(disassemble(binaries["B"])).items()
        if op == "bl" and operands.startswith(hex(start) + " ")
    ]
    assert len(wired) >= 2, (binaries["B"], hex(start), wired)
    return dict(binaries={role: o["binary_sha256"] for role, o in actors.items()},
                root=hex(actors["A"]["entry_address"]), leaf=hex(start),
                validated_calls=[hex(pc) for pc, _ in wired],
                words_checked=[len(proof["baseline_words"]), len(proof["leaf_words"])])


def measure_audit(trial):
    proof = Path(trial + "-proof")
    emitted = read(proof / "emitted.json")
    path = Path(trial + "-matched")
    result = read(path / "results.json")
    plan = read(path / "plan.json")
    assert result["plan_sha256"] == digest(path / "plan.json")
    assert result["observation_sha256"] == digest(path / "observations.jsonl")
    primary = observations(path, plan)
    assert len(primary) == 60
    receipts = {"primary": {}, "placements": {}}
    for (lane, case), samples in primary.items():
        verify_ratios(samples, result[lane]["cases"][case])
        actors = plan["actors"][lane][case]
        changed = actors["A"]["binary_sha256"] != actors["B"]["binary_sha256"]
        assert changed == (case in emitted)
        if changed:
            receipts["primary"][lane + "/" + case] = audit_words(actors, emitted[case])
        else:
            for actor in actors.values():
                assert digest(Path(actor["path"], actor["binary"])) == actor["binary_sha256"]
    assert {tuple(x) for x in plan["matched_entry_placements"]} == {
        (lane, case) for lane in LANES for case in emitted
    }
    print("Primary", sum(map(len, primary.values())), "triplets verified", flush=True)
    for size in SIZES:
        case = "backprop/" + size
        p = Path(trial + "-placement-" + size)
        alternate = read(p / "plan.json")
        data = read(p / "results.json")
        assert data["plan_sha256"] == digest(p / "plan.json")
        assert data["observations_sha256"] == digest(p / "observations.jsonl")
        assert alternate["diagnostic_of_sha256"] == digest(path / "results.json")
        assert alternate["case"] == case
        assert all(alternate[who] == result[who] for who in ("baseline", "candidate"))
        groups = observations(p, alternate, placement=True)
        assert set(groups) == {(lane, offset) for lane in LANES for offset in (0x2e00, 0x2e80)}
        for (lane, pad), samples in groups.items():
            offset = format(pad, "04x")
            key = lane + "/" + offset
            actors = alternate["actors"][key]
            assert actors["C"] == plan["actors"][lane][case]["C"]
            assert actors["A"]["entry_address"] % 0x4000 == pad
            verify_ratios(samples, data[lane]["placement"][offset])
            receipts["placements"][case + "/" + key] = audit_words(actors, emitted[case])
        print(case, sum(map(len, groups.values())), "alternate triplets verified", flush=True)
    write(proof / "timed.json", receipts)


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
        measure_audit(args.trial)
    else:
        inspect(args.trial, args.parent)
