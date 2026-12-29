"""Audit reached row offsets, guard schedules and exact private writes."""
from pathlib import Path
import sys

from attribute_window import decode
from audit_shared_sparse_tails import Trace, disassemble, fixture, leaf
from audit_deinterleaved_halfword_packs import verify
from recover_workers import digest, read, write

from audit_interleaved_gather_guards import prefix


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
        offsets = [access.pop("offsets") for access in all_reads]
        assert all_reads[0] == all_reads[1]
        assert rows + 1 <= offsets[1] <= offsets[0], offsets
        prior = read(Path("interleaved-gather-guards-proof/emitted.json"))[case]["counts"]["B"]
        assert b["counts"]["instructions"] < a["counts"]["instructions"]
        assert b["counts"]["branches"] < prior["branches"]
        code = decode((out / f'{case.replace("/", "-")}-B.asm').read_text())
        visits = b["counts"]["visits"]
        advanced = [pc for pc, (op, args) in code.items() if op == "ldp"
                    and args.startswith("x") and args.endswith(", #0x8]")
                    and visits[pc] == b["prefix"]["reaches"] + offsets[1] - rows - 1]
        assert len(advanced) == 1, (case, advanced)
        a_prefix, b_prefix = a["prefix"], b["prefix"]
        assert a_prefix["reaches"] == b_prefix["reaches"]
        assert [guard["comparisons"] for guard in a_prefix["guards"]] == [4]
        assert [guard["comparisons"] for guard in b_prefix["guards"]] == [2, 2]
        first_branch, second_branch = (guard["branch"] for guard in b_prefix["guards"])
        one, two, three, four = b_prefix["gathers"]
        assert first_branch < one < two < second_branch < three < four
        print(case, "prefixes", b_prefix["reaches"], "reached instructions",
              a["counts"]["instructions"], "→", b["counts"]["instructions"],
              "branches", a["counts"]["branches"], "→", b["counts"]["branches"],
              "offset reads", offsets, "stack words", stack,
              flush=True)
        report[case] = dict(
            symbol="_.Lfn6", objects={role: by_role[role]["object"] for role in "AB"},
            leaf_words={role: by_role[role]["words"] for role in "AB"},
            baseline={"first": a_prefix["first"]}, candidate={"first": b_prefix["first"]},
            arithmetic={role: {"first": by_role[role]["prefix"]["first"]} for role in "AB"},
            counts={role: by_role[role]["counts"] for role in "AB"},
            prefix={role: by_role[role]["prefix"] for role in "AB"},
            advanced_offset_load=advanced[0], guard_only_counts=prior,
        )
    write(out / "emitted.json", report)


if __name__ == "__main__":
    stem, parent, *flags = sys.argv[1:]
    if "--timed" in flags:
        verify(stem)
    else:
        emitted(stem, parent)
