"""Prepare the signed window store comparison and its private evidence."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_even_column_bands import aggregate, comparison
from report_matched_iteration import make_table, speedup, verified

BOUNDARIES = (("whole", "Complete call"), ("entry", "Compiled entry"))


def report(stem, decision):
    primary = Path(stem + "-matched")
    proof = Path(stem + "-proof")
    selected = Path(stem + "-selection.json")
    chosen = selected.is_file()
    data = verified(primary, selected) if chosen else read(primary / "results.json")
    emitted = read(proof / "emitted.json")
    timed = read(proof / "timed.json")
    assert emitted and len(timed["primary"]) == 2 * len(emitted) and len(timed["alternate"]) == 4 * len(emitted)
    assert len(read(Path(stem + "-qualified/qualification.json"))) == 30
    assert sum(read(Path(stem + "-replay/results.json")).values()) == 1544
    assert sum(row["checks"] for row in read(Path(stem + "-direct/results.json")).values()) == 576
    assert "631 passed; 0 failed" in Path(stem + "-tests.log").read_text()
    assert "test_aarch64_binemit ... ok" in Path(stem + "-cranelift-tests.log").read_text()
    assert "24 linked signed stores passed" in Path(stem + "-witness.log").read_text()
    aligned_path = Path(stem + "-aligned-arithmetic")
    aligned = None
    if (aligned_path / "results.json").is_file():
        aligned = read(aligned_path / "results.json")
        assert aligned["plan_sha256"] == digest(aligned_path / "plan.json")
        assert aligned["observation_sha256"] == digest(aligned_path / "observations.jsonl")
    lines = [
        "# Interleaved sign words for native window results", "", decision, "",
        f"Compared {data['baseline'][:10]} and {data['candidate'][:10]} against the same strict "
        "Clang 23.1.4 workers on Apple M3. Each case and boundary uses 48 balanced matched blocks.",
        "The 30 benchmarks match the reference in both source and decoded form. Passed 631 focused "
        "Mech tests, the AArch64 emitter tests, 1,544 linked replay checks, and 576 signed "
        "window checks. Both supported register allocators passed the 24 direct native "
        "store checks, including signed offsets, repeated values and a live output base.", "",
        "Both store sequences produce eight consecutive I64 results per pair of I32 vectors. "
        "Each new structure store interleaves a vector with its sign bits, and the first store "
        "advances the base to the second vector's destination. The arithmetic and input loads "
        "agree, and the hot loop has no copies or spills in either build.", "",
    ]
    scope = proof / "scope.json"
    if scope.is_file():
        facts = read(scope)
        assert facts["unchanged_objects"] == 29 and facts["target_limit_bytes"] == 128 * 1024
        lines.extend([
            "The selector uses the existing 128 KiB Apple L1 limit on the admitted I64 input "
            "and output spans plus any separate packed allocation. The small fixture has "
            "a 35,240-byte upper estimate. Stock and large exceed the limit even when the "
            "packed bank shares the output. Small exactly matches the broad experiment's object. "
            "All other 29 objects match the published compiler.", "",
        ])
    lines.extend(["| Size | Instructions per 24 outputs | Input vector loads | Result store instructions |",
                  "| --- | ---: | ---: | ---: |"])
    for case in emitted:
        size = case.rsplit("/", 1)[-1]
        facts = emitted[case]
        before, after = (facts[key] for key in ("baseline", "candidate"))
        counts = f"{before['instructions']} → {after['instructions']}"
        stores = f"{before['ops']['stp']} → {after['ops']['st2.4s']}"
        lines.append(f"| {size} | {counts} | {after['loads']} | {stores} |")
    tail = " | Same arithmetic loop address " if aligned else ""
    lines += ["", "## Stencil 2D ratios", "",
              "| Size | Boundary | Primary Mech/C and speedup | Fixed 0x2e00 | Fixed 0x2e80" + tail + " |",
              "| --- | --- | --- | --- | ---" + (" | ---" if aligned else "") + " |"]
    for case in sorted(emitted, key=lambda c: -data["whole"]["cases"][c]["candidate"]["ratio"]):
        for lane, boundary in BOUNDARIES:
            stage = [data[lane]["cases"][case]]
            stage += [timed["alternate"][f"{case}/{lane}/{pad}"]["ratios"] for pad in ("2e00", "2e80")]
            if aligned:
                stage.append(aligned["cases"][lane + "/" + case])
            lines.append("| " + " | ".join((case.split("/")[-1], boundary, *map(comparison, stage))) + " |")
    layout = Path(stem + "-layout-stratified.json")
    if layout.is_file():
        lines += ["", "## Equal weighting of the three measured placements", "",
                  "| Case and boundary | Speedup and 95% interval |", "| --- | --- |"]
        for k, result in read(layout).items():
            _, size, lane = k.split("/")
            lo, hi = map(speedup, result["ci95"])
            lines.append(f"| {size}, {dict(BOUNDARIES)[lane].lower()} | {speedup(result['ratio'])}"
                         f" ({lo} to {hi}) |")
    cross = proof / "small-cross-campaign.json"
    if cross.is_file():
        both = read(cross)
        lines.extend([
            "", "## Small case across both compiler comparisons", "",
            "The published, experimental and C executables match byte for byte between "
            "the two comparisons at each respective link placement. The estimate gives "
            "equal weight to each combination of campaign and layout and resamples the "
            "matched blocks within that combination.", "",
            "| Boundary | Matched entry placements, 288 triplets | Including the hot-loop alignment, 384 triplets |",
            "| --- | --- | --- |",
        ])
        for lane, boundary in BOUNDARIES:
            rows = both[lane]
            assert all(rows["identical_executables"].values())
            rendered = []
            for field in ("matched_entry_placements", "including_hot_loop_alignment"):
                row = rows[field]
                point = 100 * (row["ratio"] - 1)
                lo, hi = (100 * (value - 1) for value in row["ci95"])
                rendered.append(f"{point:+.2f}% ({lo:+.2f}% to {hi:+.2f}%)")
            lines.append(f"| {boundary} | {' | '.join(rendered)} |")
    lines += ["", "## Full optimization set", "", *aggregate(data), "", *make_table(data)]
    if chosen:
        holdout = verified(Path(stem + "-holdout-matched"), selected, holdout=True)
        lines += ["", "## Frozen holdout", "", *aggregate(holdout), "", *make_table(holdout)]
    path = Path.cwd().parent / (stem + ("-timings.md" if chosen else "-trial.md"))
    path.write_text("\n".join(lines) + "\n")
    archive(path, stem, chosen)


def archive(report, stem, chosen):
    files = {report.name: report}
    scripts = ("interleaved-widened-stores-edit.py", "interleaved-widened-stores-witness.rs",
               "verify_interleaved_widened_store.py", "audit_interleaved_widened_stores.py",
               "report_interleaved_widened_stores.py", "audit_deinterleaved_halfword_packs.py",
               "compare_halfword_pack_placement.py", "verify_checked_word_planes.py",
               "verify_paired_widened_window_stores.py", "verify_widening_replay.py", stem + ".patch")
    files.update({name: Path(name) for name in scripts})
    edit = Path(stem + "-edit.py")
    files[edit.name] = edit
    if Path(stem + "-proof/small-cross-campaign.json").is_file():
        files["summarize_signed_store_campaigns.py"] = Path("summarize_signed_store_campaigns.py")
    intervals = report.with_name(stem + "-intervals.md")
    if intervals.is_file():
        files[intervals.name] = intervals
    names = {"commit", "provenance.json", "emitted.json", "timed.json", "plan.json",
             "observations.jsonl", "results.json", "qualification.json", "holdout.json", "driver-link.json"}
    for folder in Path.cwd().glob(stem + "-*"):
        if folder.is_file() and folder.suffix in (".json", ".log") and not folder.name.endswith("-archive.log"):
            files[folder.name] = folder
        if not folder.is_dir():
            continue
        for path in folder.iterdir():
            if path.is_file() and (path.name in names or folder.name.endswith("-proof") and path.suffix == ".asm"):
                files[str(path.relative_to(Path.cwd()))] = path
    archive = report.with_name(stem + ("-evidence.tar.gz" if chosen else "-diagnostic.tar.gz"))
    with tarfile.open(archive, "w:gz", compresslevel=4) as handle:
        for name, path in sorted(files.items()):
            handle.add(path, arcname=name, recursive=False)
    with tarfile.open(archive) as handle:
        assert len(handle.getmembers()) == len(files)
        assert all(member.isfile() and handle.extractfile(member).read() == files[member.name].read_bytes()
                   for member in handle.getmembers())
    print(archive.name, len(files), "verified members", digest(archive))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--decision", required=True)
    args = parser.parse_args()
    report(args.stem, args.decision)
