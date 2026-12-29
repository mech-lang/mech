"""Verify exactly which gather loads the emitted range guards admit."""
from pathlib import Path
import re
import sys

from attribute_window import decode
from audit_shared_sparse_tails import Trace, disassemble, fixture, leaf
from audit_deinterleaved_halfword_packs import verify
from recover_workers import digest, read, write

GATHER = re.compile(r"d\d+, \[x\d+, x\d+, lsl #3\]")


def prefix(assembly, trace):
    code = decode(assembly)
    reached = {pc for pc, count in trace.visits.items() if count}
    madds = [pc for pc in reached if code[pc][0] == "fadd.2d"]
    assert len(madds) == 2
    first_add, last_add = sorted(madds)
    weight_shuffles = [pc for pc in code if pc in reached and pc < first_add
                       and code[pc][0] in ("uzp1.2d", "uzp2.2d")]
    assert len(weight_shuffles) == 2
    search = range(weight_shuffles[0], last_add + 4, 4)
    multiplications = [pc for pc in search if code[pc][0] == "fmul.2d"]
    assert len(multiplications) == 2 and multiplications[0] < first_add
    decline = trace.decline()
    guards = [pc for pc in search if pc in reached and code[pc][0] == "b.hs"
              and trace.branch(code[pc][1]) == decline and code[pc - 4][0] == "ccmp"]
    assert 1 <= len(guards) <= 2
    gathers = [pc for pc in range(guards[0] + 4, last_add + 4, 4)
               if code[pc][0] == "ldr" and GATHER.fullmatch(code[pc][1])]
    assert len(gathers) == 4
    assert all(trace.visits[pc] == trace.visits[first_add] for pc in guards + gathers)
    facts = []
    for guard in guards:
        cmp = guard - 4
        while code[cmp][0] == "ccmp":
            cmp -= 4
        assert code[cmp][0] == "cmp"
        facts.append(dict(first=cmp, branch=guard, comparisons=(guard - cmp) // 4))
    assert all("[sp" not in code[pc][1] for pc in range(facts[0]["first"], last_add + 4, 4))
    assert sum(record["comparisons"] for record in facts) == 4
    return dict(first=facts[0]["first"], guards=facts, gathers=gathers,
                multiply=multiplications, add=[first_add, last_add],
                reaches=trace.visits[first_add])


def emitted(stem, parent):
    out = Path(stem + "-proof")
    out.mkdir(exist_ok=True)
    probes = read(Path(stem + "-probe-objects/results.json"))
    changed = {case for case, row in probes.items() if row["changed"]}
    assert len(probes) == 30 and changed == {"spmv/" + size for size in ("small", "stock", "large")}
    report = {}
    for case in sorted(changed):
        regions, rows, terms = fixture(Path("cases", case, "typed-inputs.json"))
        by_role = {}
        for role in "AB":
            object_path = (Path(parent + "-qualified", case, "original", "entry.o") if role == "A"
                           else Path(stem + "-probe-objects", case, "entry.o"))
            assembly = disassemble(object_path)
            (out / f'{case.replace("/", "-")}-{role}.asm').write_text(assembly)
            tracer = Trace(assembly, regions)
            counts = tracer.run(rows, terms)
            scoped = prefix(assembly, tracer)
            by_role[role] = dict(object=digest(object_path), words=leaf(assembly)[1],
                                 counts=counts, prefix=scoped)
        a, b = (by_role[role] for role in "AB")
        assert b["object"] == probes[case]["sha256"]
        all_reads = [counts["access"].copy() for counts in (a["counts"], b["counts"])]
        stack = [access.pop("stack", 0) for access in all_reads]
        assert all_reads[0] == all_reads[1]
        assert stack[1] <= stack[0] + 2, stack
        a_prefix, b_prefix = a["prefix"], b["prefix"]
        assert a_prefix["reaches"] == b_prefix["reaches"]
        assert [guard["comparisons"] for guard in a_prefix["guards"]] == [4]
        assert [guard["comparisons"] for guard in b_prefix["guards"]] == [2, 2]
        first_branch, second_branch = (guard["branch"] for guard in b_prefix["guards"])
        one, two, three, four = b_prefix["gathers"]
        assert first_branch < one < two < second_branch < three < four
        print(case, "prefixes", b_prefix["reaches"], "reached instructions",
              a["counts"]["instructions"], "→", b["counts"]["instructions"],
              "first read guard", a_prefix["guards"], "→", b_prefix["guards"],
              flush=True)
        report[case] = dict(
            symbol="_.Lfn6", objects={role: by_role[role]["object"] for role in "AB"},
            leaf_words={role: by_role[role]["words"] for role in "AB"},
            baseline={"first": a_prefix["first"]}, candidate={"first": b_prefix["first"]},
            arithmetic={role: {"first": by_role[role]["prefix"]["first"]} for role in "AB"},
            counts={role: by_role[role]["counts"] for role in "AB"},
            prefix={role: by_role[role]["prefix"] for role in "AB"},
        )
    write(out / "emitted.json", report)


if __name__ == "__main__":
    stem, parent, *flags = sys.argv[1:]
    if "--timed" in flags:
        verify(stem)
    else:
        emitted(stem, parent)
