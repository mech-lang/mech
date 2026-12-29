"""Render the checked sparse-prefix experiment and verify its private archive."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_even_column_bands import aggregate, comparison
from report_matched_iteration import make_table, verified


def render(stem, note):
    selection = Path(stem + "-selection.json")
    chosen = selection.is_file()
    path = Path(stem + "-matched")
    main = verified(path, selection) if chosen else read(path / "results.json")
    proof = Path(stem + "-proof")
    trace = read(proof / "emitted.json")
    links = read(proof / "timed.json")
    assert len(links["primary"]) == 2 * len(trace) and len(links["alternates"]) == 4 * len(trace)
    eager = read(Path("carried-sparse-prefix-proof/emitted.json"))
    recovery = read(Path(stem + "-recovery/results.json"))
    passed = Path(stem + "-tests-summary.log").read_text()
    focused = 630 if len(trace) == 3 else 631
    assert f"{focused} passed; 0 failed" in passed
    assert "carried_keys_keep_the_exact_tail_and_fail_at_their_own_row ... ok" in passed
    assert sum(item["cases"] for item in recovery.values()) == 1428
    assert len(read(Path(stem + "-qualified/qualification.json"))) == 30
    lines = [
        "# Carrying raw ELLPACK keys across rows", "",
        note, "",
        f"Compared compiler {main['baseline'][:10]} with {main['candidate'][:10]} against the same strict "
        "Clang 23.1.4 C workers on Apple M3. Each case and timing boundary uses 48 paired comparisons. "
        "All 30 optimization cases matched the reference from both source and decoded artifacts. "
        f"All {focused} focused native tests and 1,428 linked outputs, exact error-origin, and recovery checks passed.",
        "", "The fixed-row loop loads the next group's first two raw key words after it consumes the current "
        "prefix. It carries the keys to the next iteration. The next group performs the same validation before "
        "indirect reads. Both shapes bound the next raw load by the actual final group, and retain the original "
        "ordered products and additions and the same private publication. The issued loads replace the older prefetch hints.",
        "", "## Reached work by input size", "",
        "| Size | Issued instructions | Prefetch hints | Raw prefix words loaded in the prior group | Median instructions from prefix load to gather |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    for case in trace:
        a, b = (trace[case][role]["counts"] for role in "AB")
        early = f"{b['early_prefix_words']:,}"
        instructions = f"{a['instructions']:,} → {b['instructions']:,}"
        hints = f"{a['ops'].get('prfm',0):,} → {b['ops'].get('prfm',0):,}"
        distance = f"{a['prefix_to_gather_median']:g} → {b['prefix_to_gather_median']:g}"
        lines.append(f"| {case.split('/')[-1]} | {instructions} | {hints} | {early} | {distance} |")
    lines.extend(["", "The instruction trace checks the exact loads, gathers, arithmetic and output stores. "
                       "It records the instruction distance between each actual prefix key load and the first "
                       "gather using that key. Both measured revisions access the same rows and terms. "
                       "Every stack access is in the prologue or epilogue. The earlier preflight loaded the "
                       "following keys before using the current keys. That live-range overlap issued more "
                       "instructions at all sizes and the earlier version remained untimed.",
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
    methods = "" if len(trace) == 3 else (
        " The single-row streamed integer schedule uses the existing Apple Silicon data working-set rule. "
        " Small and stock ELLPACK retain their previous two-row compiler objects.")
    lines.extend(["", f"Matched worker roots agree at all {len(all_links)} placements. "
                       f"Leaf starts agree in {same}/{len(all_links)}. "
                       f"All linked numerical words match each revision's object. {30-len(trace)} optimization "
                       f"workers are byte-identical. The sample audit covers 2,880 primary and "
                       f"{192*len(trace):,} alternate triplets." + methods,
                  "", "## All 30 optimization cases", "", *aggregate(main), "", *make_table(main)])
    aligned = Path(stem + "-stock-padding-aligned")
    if (aligned / "results.json").is_file():
        diagnostic = read(aligned / "results.json")
        assert diagnostic["plan_sha256"] == digest(aligned / "plan.json")
        assert diagnostic["observations_sha256"] == digest(aligned / "observations.jsonl")
        lines.extend(["", "## Stock entry with the padding transfer aligned", "",
                      "The separate diagnostic keeps each of the original 0x2e80 workers in turn "
                      "and relinks the counterpart so the sampled padding transfer has the exact "
                      "same address. Every numerical word and output matches its original. "
                      "The relink moves the counterpart's entry and leaf. Both aligned comparisons "
                      "still slow down, so matching that instruction alone leaves the regression.",
                      "", "| Anchored revision | Compiled entry Mech/C and speedup interval |",
                      "| --- | ---: |"])
        for role, row in diagnostic["cases"].items():
            lines.append(f"| {role} | {comparison(row)} |")
    new_profile = Path(stem + "-profile/results.json")
    if new_profile.is_file():
        profiles = [read(path)["cases"]["ellpack/large"] for path in (
            Path("sparse-dependency-baseline-ellpack/results.json"), new_profile)]
        for role, profile in zip("AB", profiles, strict=True):
            assert profile["object"] == trace["ellpack/large"][role]["object"]
        lines.extend(["", "## Large ELLPACK profiles", "",
                      "The profiler links the same numerical words as the timed workers. "
                      "The most-sampled instruction is still part of the raw suffix OR. "
                      "The proportions describe sampled positions.", "",
                      "| Sampling period | Previous OR instruction share | Current OR instruction share |",
                      "| --- | ---: | ---: |"])
        for period in (173, 277):
            shares = []
            for profile in profiles:
                samples = profile["samples"][f"Mech-{period}"]
                hit = samples["hot"][0]
                assert hit["op"] == "orr"
                shares.append(f"{hit['count'] / sum(samples['symbols'].values()):.1%}")
            lines.append(f"| {period} | {shares[0]} | {shares[1]} |")
    if chosen:
        holdout = verified(Path(stem + "-holdout-matched"), selection, holdout=True)
        lines.extend(["", "## Frozen holdout", "", *aggregate(holdout), "", *make_table(holdout)])
    output = Path.cwd().parent / (stem + ("-timings.md" if chosen else "-trial.md"))
    output.write_text("\n".join(lines) + "\n")
    files = {output.name: output}
    intervals = output.with_name(stem + "-intervals.md")
    if intervals.is_file():
        files[intervals.name] = intervals
    names = ("audit_carried_sparse_prefix.py", "audit_shared_sparse_tails.py", "install_carried_sparse_prefix.py",
             "delay_carried_sparse_prefix.py", "run_carried_sparse_focused.py", "verify_carried_prefix_recovery.py",
             "report_delayed_sparse_prefix.py", "verify_gather_prefix.py", "diagnose_carry_stock_placement.py", stem + ".patch",
             "carried-sparse-prefix.patch", "carried-sparse-prefix-first-test.log",
             "scope_carried_sparse_prefix.py", "profile_published_sparse.py")
    files.update({name: Path(name) for name in names})
    for file in Path("carried-sparse-prefix-proof").iterdir():
        if file.is_file():
            files[str(file)] = file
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
