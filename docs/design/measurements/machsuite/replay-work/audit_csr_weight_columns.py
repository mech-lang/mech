"""Verify the reached sparse prefix, including gather-to-accumulator dependencies."""
from collections import Counter
from pathlib import Path
import re
import sys

from attribute_window import decode
from audit_shared_sparse_tails import Trace, disassemble, fixture, leaf, paired_key_guard
from recover_workers import digest, read, write

SIZES = ("small", "stock", "large")
GATHER = re.compile(r"d\d+, \[x\d+, x\d+, lsl #3\]")
FP_REGISTER = re.compile(r"[dvq](\d+)")


def path(assembly):
    code = decode(assembly)
    guard = paired_key_guard(assembly)
    stack_ops = []
    seen = Counter()
    depths = {}
    sums = []
    last = guard
    for pc in range(guard + 4, max(code), 4):
        op, args = code[pc]
        if op == "b" or op.startswith(("b.", "cb", "tb", "ret")):
            break
        seen[op] += 1
        if "[sp" in args:
            stack_ops.append(pc)
        regs = FP_REGISTER.findall(args)
        if op == "ldr" and GATHER.fullmatch(args):
            [target] = regs
            depths[target] = 1
        elif op in ("ldr", "ldur", "ldp"):
            for target in regs:
                depths[target] = 0
        elif op in ("zip1.2d", "uzp1.2d", "uzp2.2d", "fmul.2d", "fadd.2d", "mov.16b"):
            target, *sources = regs
            chain = max((depths.get(source, 0) for source in sources), default=0)
            depths[target] = chain + 1 if chain else 0
            if op == "fadd.2d":
                sums.append(depths[target])
        last = pc
    assert seen["fmul.2d"] == seen["fadd.2d"] == 2, (guard, seen)
    shuffles = sum(seen[name] for name in ("uzp1.2d", "uzp2.2d"))
    early = [pc for pc in range(max(0, guard - 64), guard, 4)
             if code[pc][0] in ("uzp1.2d", "uzp2.2d")]
    assert sum(GATHER.fullmatch(code[pc][1]) is not None for pc in range(guard + 4, last + 4, 4)) == 4
    return dict(guard=guard, through=last, shuffles_after_guard=shuffles,
                nearby_early_shuffles=early, gather_to_sum=sums,
                stack_ops=stack_ops, post_guard=seen)


def trace(stem, parent, baseline_only=False):
    path_name = Path(stem + "-proof")
    path_name.mkdir(exist_ok=True)
    changed = {"spmv/" + size for size in SIZES}
    if not baseline_only:
        probe = read(Path(stem + "-probe-objects/results.json"))
        assert len(probe) == 30
        assert {case for case, row in probe.items() if row["changed"]} == changed
    evidence = {}
    for case in sorted(changed):
        regions, rows, terms = fixture(Path("cases", case, "typed-inputs.json"))
        objects = {"A": Path(parent + "-qualified", case, "original", "entry.o")}
        if not baseline_only:
            objects["B"] = Path(stem + "-probe-objects", case, "entry.o")
            assert digest(objects["B"]) == probe[case]["sha256"]
        for_role = {}
        for role, obj in objects.items():
            asm = disassemble(obj)
            (path_name / (case.replace("/", "-") + "-" + role + "-object.asm")).write_text(asm)
            reached = Trace(asm, regions).run(rows, terms)
            local = path(asm)
            for_role[role] = dict(object=digest(obj), words=leaf(asm)[1], counts=reached, local=local)
            print(case, role, reached["instructions"], local, flush=True)
        if baseline_only:
            continue
        a, b = (for_role[role] for role in "AB")
        assert a["local"]["shuffles_after_guard"] == 2
        assert b["local"]["shuffles_after_guard"] == 0
        assert len(b["local"]["nearby_early_shuffles"]) == 2
        assert all(y < x for x, y in zip(a["local"]["gather_to_sum"], b["local"]["gather_to_sum"]))
        assert not b["local"]["stack_ops"]
        assert a["counts"]["access"] == b["counts"]["access"]
        assert b["counts"]["instructions"] <= a["counts"]["instructions"] + rows // 2
        evidence[case] = dict(**for_role, prefix={role: local["local"]["guard"]
                                                   for role, local in for_role.items()})
    if not baseline_only:
        write(path_name / "emitted.json", evidence)


if __name__ == "__main__":
    stem, parent, *flags = sys.argv[1:]
    trace(stem, parent, "--baseline-only" in flags)
