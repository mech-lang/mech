"""Render the checked sparse-prefix experiment and verify its private archive."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_even_column_bands import aggregate, comparison
from report_matched_iteration import make_table, speedup, verified


def render(stem, note):
    selection = Path(stem + "-selection.json")
    chosen = selection.is_file()
    path = Path(stem + "-matched")
    main = verified(path, selection) if chosen else read(path / "results.json")
    proof = Path(stem + "-proof")
    trace = read(proof / "emitted.json")
    links = read(proof / "timed.json")
    assert len(links["primary"]) == 2 * len(trace) and len(links["alternates"]) == 4 * len(trace)
    recovery = read(Path(stem + "-recovery/results.json"))
    passed = Path(stem + "-tests-summary.log").read_text()
    assert set(trace) == {"ellpack/small", "ellpack/stock"}
    focused = 631
    assert f"{focused} passed; 0 failed" in passed
    assert "carried_keys_keep_the_exact_tail_and_fail_at_their_own_row ... ok" in passed
    assert sum(item["cases"] for item in recovery.values()) == 1428
    assert len(read(Path(stem + "-qualified/qualification.json"))) == 30
    lines = [
        "# Staging sparse row keys with the existing prefetches", "",
        note, "",
        f"Compared compiler {main['baseline'][:10]} with {main['candidate'][:10]} against the same strict "
        "Clang 23.1.4 C workers on Apple M3. Each case and timing boundary uses 48 paired comparisons. "
        "All 30 optimization cases matched the reference from both source and decoded artifacts. "
        f"All {focused} focused native tests and 1,428 linked outputs, exact error-origin, and recovery checks passed.",
        "", "The fixed-row loop loads the next group's first two raw key words after it consumes the current "
        "prefix. It carries the keys to the next iteration. The next group performs the same validation before "
        "indirect reads. Both shapes bound the next raw load by the actual final group, and retain the original "
        "ordered products and additions and the same private publication. The trace compares the complete sequence "
        "of distant prefetch addresses and requires them all to match.",
        "", "## Reached work by input size", "",
        "| Size | Issued instructions | Branches | Prefetch hints | Raw prefix words loaded in the prior group | Instructions from prefix load to gather, median | Repeated stack operands |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for case in trace:
        a, b = (trace[case][role]["counts"] for role in "AB")
        early = f"{b['early_prefix_words']:,}"
        instructions = f"{a['instructions']:,} → {b['instructions']:,}"
        hints = f"{a['ops'].get('prfm',0):,} → {b['ops'].get('prfm',0):,}"
        distance = f"{a['prefix_to_gather_median']:g} → {b['prefix_to_gather_median']:g}"
        branches = f"{a['branches']:,} → {b['branches']:,}"
        repeated = [sum(count for count in row["stack_sites"].values() if count > 1) for row in (a, b)]
        lines.append(f"| {case.split('/')[-1]} | {instructions} | {branches} | {hints} | {early} | {distance} | {repeated[0]} → {repeated[1]} |")
    lines.extend(["", "The instruction trace checks the exact loads, gathers, arithmetic and output stores. "
                       "It records the instruction distance between each actual prefix key load and the first "
                       "gather using that key. Both measured revisions access the same rows and terms. "
                       "Instruction distance counts operations along the verified path.",
                  "", "## ELLPACK matched ratios", "",
                  "| Size | Boundary | Primary Mech/C and speedup interval | Fixed 0x2e00 | Fixed 0x2e80 |",
                  "| --- | --- | ---: | ---: | ---: |"])
    for case in sorted(trace, key=lambda name: main["whole"]["cases"][name]["candidate"]["ratio"], reverse=True):
        size = case.split("/")[-1]
        alt = read(Path(stem + "-placement-" + size, "results.json"))
        for lane, name in (("whole", "Complete call"), ("entry", "Compiled entry")):
            p = comparison(main[lane]["cases"][case])
            a, b = (comparison(alt[lane]["placement"][offset]) for offset in ("2e00", "2e80"))
            lines.append(f"| {size} | {name} | {p} | {a} | {b} |")
    all_links = [*links["primary"].values(), *links["alternates"].values()]
    same = sum(row["A"]["leaf"] == row["B"]["leaf"] for row in all_links)
    methods = " Large ELLPACK retains the previous single-row compiler object."
    lines.extend(["", f"Matched worker roots agree at all {len(all_links)} placements. "
                       f"Leaf starts agree in {same}/{len(all_links)}. "
                       f"All linked numerical words match each revision's object. {30-len(trace)} optimization "
                       f"workers are byte-identical. The sample audit covers 2,880 primary and "
                       f"{192*len(trace):,} alternate triplets." + methods,
                  "", "## All 30 optimization cases", "", *aggregate(main), "", *make_table(main)])
    combined = read(Path(stem + "-layout-stratified.json"))
    lines.extend(["", "## Diagnostic across measured placements", "",
                  "Each of the three placements has equal weight. The calculation resamples the 48 "
                  "matched blocks within each placement. Absolute ratios and parity counts come from the "
                  "primary schedule.", "",
                  "| Size | Complete-call speedup and 95% interval | Compiled-entry speedup and 95% interval |",
                  "| --- | ---: | ---: |"])
    for case in trace:
        size = case.split("/")[-1]
        data = [combined[case + "/" + lane] for lane in ("whole", "entry")]
        row = [f"{speedup(item['ratio'])} ({speedup(item['ci95'][0])} to {speedup(item['ci95'][1])})"
               for item in data]
        lines.append("| " + " | ".join((size, *row)) + " |")
    if chosen:
        holdout = verified(Path(stem + "-holdout-matched"), selection, holdout=True)
        lines.extend(["", "## Frozen holdout", "", *aggregate(holdout), "", *make_table(holdout)])
    output = Path.cwd().parent / (stem + ("-timings.md" if chosen else "-trial.md"))
    output.write_text("\n".join(lines) + "\n")
    files = {output.name: output}
    intervals = output.with_name(stem + "-intervals.md")
    if intervals.is_file():
        files[intervals.name] = intervals
    names = ("audit_carried_sparse_prefix.py", "audit_shared_sparse_tails.py", "retain_distant_sparse_hints.py",
             "run_carried_sparse_focused.py", "verify_carried_prefix_recovery.py",
             "report_retained_distant_sparse_hints.py", "summarize_even_column_layouts.py", stem + ".patch")
    files.update({name: Path(name) for name in names})
    for file in Path.cwd().glob(stem + "-*"):
        if file.is_file() and file.suffix in (".json", ".jsonl", ".log") and not file.name.endswith("-archive.log"):
            files[file.name] = file
    sections = ("compiler", "proof", "matched", "qualified", "recovery", "placement-*",
                "holdout-qualified", "holdout-matched", "profile", "stock-padding-aligned")
    for section in sections:
        for folder in Path.cwd().glob(stem + "-" + section):
            for item in folder.rglob("*"):
                if not item.is_file() or "compact_runtime" in item.parts:
                    continue
                is_summary = item.name in ("commit", "provenance.json", "plan.json", "observations.jsonl",
                                           "results.json", "timed.json", "emitted.json", "holdout.json",
                                           "qualification.json", "driver-link.json")
                if is_summary or section in ("proof", "profile") and item.suffix in (".asm", ".samples", ".txt"):
                    files[str(item.relative_to(Path.cwd()))] = item
    bundle = output.with_name(stem + ("-evidence.tar.gz" if chosen else "-diagnostic.tar.gz"))
    with tarfile.open(bundle, "w:gz", compresslevel=4) as archive:
        for name, file in sorted(files.items()):
            archive.add(file, arcname=name, recursive=False)
    with tarfile.open(bundle) as archive:
        assert len(archive.getmembers()) == len(files)
        assert all(member.isfile() and archive.extractfile(member).read() == files[member.name].read_bytes()
                   for member in archive.getmembers())
    print(bundle.name, len(files), "verified members", digest(bundle))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--decision", required=True)
    args = parser.parse_args()
    render(args.stem, args.decision)
