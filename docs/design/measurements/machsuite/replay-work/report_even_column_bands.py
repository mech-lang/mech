"""Prepare the verified comparison and reproducible private evidence archive."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_matched_iteration import KEYS, make_table, speedup, verified
from time_recovered_matrix import geomean


def comparison(result):
    a, b, _ = (result[key]["ratio"] for key in KEYS)
    estimate = result["speedup"]
    lo, hi = map(speedup, estimate["ci95"])
    return f"{a:.3f}× → {b:.3f}×, {speedup(estimate['ratio'])} ({lo} to {hi})"


def tally(result, role, lanes):
    return sum(all(result[lane]["cases"][case][role]["ci95"][1] < 1 for lane in lanes)
               for case in result["whole"]["cases"])


def aggregate(result):
    out = []
    for lane, name in (("whole", "Complete call"), ("entry", "Compiled entry")):
        values = result[lane]["cases"].values()
        a, b, gain = [geomean(case[key]["ratio"] for case in values) for key in KEYS]
        counts = [tally(result, who, (lane,)) for who in ("baseline", "candidate")]
        out.append(f"{name} geometric mean {a:.3f}× → {b:.3f}× ({speedup(gain)}). "
                   f"Upper 95% bound below 1× in {counts[0]}/{len(values)} → {counts[1]}/{len(values)}.")
    a, b = [tally(result, who, ("whole", "entry")) for who in ("baseline", "candidate")]
    return [*out, f"Both boundaries {a}/{len(values)} → {b}/{len(values)}."]


def report(stem, decision):
    selection = Path(stem + "-selection.json")
    chosen = selection.is_file()
    main = (verified(Path(stem + "-matched"), selection) if chosen
            else read(Path(stem + "-matched/results.json")))
    proof = Path(stem + "-proof")
    emitted = read(proof / "emitted.json")
    timed = read(proof / "timed.json")
    assert len(timed["primary"]) == 6 and len(timed["alternates"]) == 12
    recovery = read(Path(stem + "-recovery/results.json"))
    publication = read(Path(stem + "-publication/results.json"))
    assert sum(map(len, recovery.values())) == 114
    assert sum(len(row["automatic_before"]) for row in publication.values()) == 114

    tests = read(Path(stem + "-test-comparison.json"))
    assert tests["focused_passed"] == 630
    for role, variant in (("A", "parent"), ("B", "candidate")):
        assert tests[role]["log_sha256"] == digest(Path(stem + "-" + variant + "-test-reproduction.log"))
    assert len(emitted) == 3
    example = emitted["backprop/stock"]
    lines = [
        "# Once-per-product shape checks for four-row dot bands", "", decision, "",
        f"Compared {main['baseline'][:10]} and {main['candidate'][:10]} against strict Clang 23.1.4 "
        "on Apple M3. Each case and boundary uses 48 matched blocks. Only the three Backprop "
        "workers changed. All 30 cases checked original and decoded outputs. The direct leaf "
        f"test passed among 630 focused cases. The broader suite recorded 1,816 passes, seven failures "
        f"and eight ignored tests. {len(tests['reproduced'])} of those failures reproduce on the accepted "
        "compiler and candidate. The linked checks passed 114 replay and 114 publication cases.",
        "", "The compiled function dispatches positive even contractions once before the band loop. "
        "Zero and odd counts reach the original checked dot schedule. The root instructions are identical "
        "in the emitted objects and both leaf frames stay at 16 bytes. The exact leaves grow from "
        f"{example['A']['leaf_bytes']} to {example['B']['leaf_bytes']} bytes.",
        "", "## Reached work in one product", "",
        "| Rows × terms | Extent branches | All branches | Reached instructions | Multiply and ordered add counts each |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    for shape in ("64x64", "64x13", "64x3", "4x0"):
        a, b = (example[role]["paths"][shape] for role in "AB")
        changes = [f"{a[key]:,} → {b[key]:,}" for key in ("extent_tests", "branches", "instructions")]
        assert a["multiply_count"] == a["addition_count"] == b["multiply_count"] == b["addition_count"]
        lines.append("| " + " | ".join((shape.replace("x", "×"), *changes, f"{a['multiply_count']:,}")) + " |")
    lines.extend(["", "The instruction trace accounts for every reached input address and output store in "
                       "each tested shape. The linked tests check the resulting bits, including short extents, "
                       "empty inputs, exact accumulation, and the existing allocation and publication rules.",
                  "", "## Backprop ratios", "",
                  "| Size | Boundary | Primary Mech/C and speedup interval | Fixed 0x2e00 | Fixed 0x2e80 |",
                  "| --- | --- | ---: | ---: | ---: |"])
    for case in sorted(emitted, key=lambda name: main["whole"]["cases"][name]["candidate"]["ratio"], reverse=True):
        size = case.split("/")[-1]
        extra = read(Path(stem + "-placement-" + size, "results.json"))
        for lane, label in (("whole", "Complete call"), ("entry", "Compiled entry")):
            primary = comparison(main[lane]["cases"][case])
            alternate = [comparison(extra[lane]["placement"][pad]) for pad in ("2e00", "2e80")]
            lines.append("| " + " | ".join((size, label, primary, *alternate)) + " |")
    layouts = (*timed["primary"].values(), *timed["alternates"].values())
    same = sum(stage["A"]["leaf"] == stage["B"]["leaf"] for stage in layouts)
    lines.extend(["", f"Both revisions have the exact same entry addresses in the 18 linked comparisons. "
                       f"The native leaf starts match in {same}/18 and its numerical words match each compiler's object.",
                  "", "## Exploratory comparison across layouts", "",
                  "The summary gives equal weight to the three measured layouts, including the primary link. "
                  "It resamples the matched blocks independently within each layout. The primary results above "
                  "still determine absolute Mech/C ratios and strict parity counts.", "",
                  "| Size | Complete-call speedup and 95% interval | Compiled-entry speedup and 95% interval |",
                  "| --- | ---: | ---: |"])
    combined = read(Path(stem + "-layout-stratified.json"))
    for size in ("small", "stock", "large"):
        row = [size]
        for lane in ("whole", "entry"):
            estimate = combined[f"backprop/{size}/{lane}"]
            lo, hi = map(speedup, estimate["ci95"])
            row.append(f"{speedup(estimate['ratio'])} ({lo} to {hi})")
        lines.append("| " + " | ".join(row) + " |")
    lines.extend(["", "## All 30 optimization cases", "", *aggregate(main), "", *make_table(main)])
    if chosen:
        holdout = verified(Path(stem + "-holdout-matched"), selection, holdout=True)
        lines.extend(["", "## Frozen holdout", "", *aggregate(holdout), "", *make_table(holdout)])
    output = Path.cwd().parent / (stem + ("-timings.md" if chosen else "-trial.md"))
    output.write_text("\n".join(lines) + "\n")
    files = {output.name: output}
    intervals = output.with_name(stem + "-intervals.md")
    if intervals.is_file():
        files[intervals.name] = intervals
    names = ("audit_even_column_bands.py", "install_even_column_bands.py", "report_even_column_bands.py",
             "verify_backprop_square_recovery.py", "verify_backprop_publication.py",
             "compare_even_column_tests.py", "summarize_even_column_layouts.py", stem + ".patch")
    files.update({name: Path(name) for name in names})
    for item in Path.cwd().glob(stem + "-*"):
        if item.is_file() and item.suffix in (".jsonl", ".json", ".log") and not item.name.endswith("-archive.log"):
            files[item.name] = item
    for section in ("compiler", "proof", "matched", "qualified", "placement-*", "recovery",
                    "publication", "holdout-matched", "holdout-qualified", "warm-profile"):
        for folder in Path.cwd().glob(stem + "-" + section):
            for item in folder.rglob("*"):
                if not item.is_file() or "compact_runtime" in item.parts:
                    continue
                small = item.name in ("plan.json", "observations.jsonl", "results.json",
                                      "timed.json", "emitted.json", "qualification.json", "commit",
                                      "provenance.json", "driver-link.json", "attribution.json")
                profile = section in ("proof", "warm-profile") and item.suffix in (".asm", ".txt")
                if small or profile:
                    files[str(item.relative_to(Path.cwd()))] = item
    bundle = output.with_name(stem + ("-evidence.tar.gz" if chosen else "-diagnostic.tar.gz"))
    with tarfile.open(bundle, "w:gz", compresslevel=4) as archive:
        for name, path in sorted(files.items()):
            archive.add(path, arcname=name, recursive=False)
    with tarfile.open(bundle) as archive:
        assert len(archive.getmembers()) == len(files)
        assert all(item.isfile() and archive.extractfile(item).read() == files[item.name].read_bytes()
                   for item in archive.getmembers())
    print(bundle.name, len(files), "verified members", digest(bundle))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--decision", required=True)
    args = parser.parse_args()
    report(args.stem, args.decision)
