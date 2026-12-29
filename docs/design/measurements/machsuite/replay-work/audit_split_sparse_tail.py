"""Verify reached gather-fold work and all timed links for the suffix experiment."""
from argparse import ArgumentParser
from pathlib import Path

from audit_carried_sparse_prefix import FixedTrace, disassemble, input_data, leaf, verify
from recover_workers import digest, read, write


def loop_start(trace):
    candidates = []
    for pc, visits in trace.visits.items():
        op, args = trace.asm[pc]
        if op == "b" or op.startswith(("b.", "cb", "tb")):
            target = trace.branch(args.split(";", 1)[0].strip())
            if target < pc:
                candidates.append((visits, target))
    return max(candidates)[1]


def preflight(stem, parent):
    probes = Path(stem + "-probe-objects")
    changed = {case for case, result in read(probes / "results.json").items() if result["changed"]}
    assert changed == {"ellpack/small", "ellpack/stock", "ellpack/large"}, changed
    proof = Path(stem + "-proof")
    proof.mkdir(exist_ok=True)
    results = {}
    for case in sorted(changed):
        size = case.split("/")[-1]
        inputs, expected, width = input_data(case)
        sources = {name: source for name, _, source in inputs}
        row_count = len(expected)
        batch = 1 if size == "large" else 2
        expected_rows = [
            row for row in range(row_count - row_count % batch)
            if any(sources[bank][row * width + term] for bank in ("weights", "columns")
                   for term in (4, 5))
            and not any(sources[bank][row * width + term] for bank in ("weights", "columns")
                        for term in range(6, width))
        ]
        evidence = {}
        prefix = {}
        for role, obj in (("A", Path(parent + "-qualified", case, "original", "entry.o")),
                          ("B", probes / case / "entry.o")):
            assembly = disassemble(obj)
            (proof / f"{size}-{role}-object.asm").write_text(assembly)
            trace = FixedTrace(assembly, inputs, expected, width, batch)
            counts = trace.run()
            del counts["read_ordinals"]
            prefix[role] = loop_start(trace)
            _, words = leaf(assembly)
            evidence[role] = dict(object=digest(obj), words=words, bytes=4 * len(words), counts=counts)
        a, b = (evidence[role]["counts"] for role in "AB")
        saved = a["access"]["vector"] - b["access"]["vector"]
        assert saved == len(expected_rows) * (width - 6), (case, saved, expected_rows)
        assert a["access"]["output"] == b["access"]["output"] == row_count
        assert a["hint_addresses"] == b["hint_addresses"]
        results[case] = {**evidence, "prefix": prefix, "rows": row_count,
                         "rows_shortened": len(expected_rows), "indexed_loads_saved": saved}
        print(case, "output words checked", row_count, "indexed loads", a["access"]["vector"],
              "→", b["access"]["vector"], "instructions", a["instructions"], "→", b["instructions"],
              "stack", a["access"]["stack"], "→", b["access"]["stack"], flush=True)
    write(proof / "emitted.json", results)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--parent")
    args = parser.parse_args()
    if args.parent:
        preflight(args.stem, args.parent)
    else:
        verify(args.stem)
