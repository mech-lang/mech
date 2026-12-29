"""Record the measured unsigned packing change and its verified evidence."""
from argparse import ArgumentParser
from itertools import product
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_even_column_bands import aggregate, comparison
from report_matched_iteration import NAMES, make_table, speedup, verified

TIMES = (("whole", "Complete call"), ("entry", "Compiled entry"))


def measure(stem):
    root = Path(stem + "-matched")
    selection = Path(stem + "-selection.json")
    data = verified(root, selection) if selection.is_file() else read(root / "results.json")
    proof = Path(stem + "-proof")
    facts, trace, timed = (read(proof / f"{key}.json") for key in ("emitted", "pack-trace", "timed"))
    assert len(facts) == len(trace)
    assert len(timed["primary"]) == 2 * len(facts)
    assert len(timed["alternate"]) == 4 * len(facts)
    assert len(read(Path(stem + "-qualified/qualification.json"))) == 30
    assert sum(read(Path(stem + "-replay/results.json")).values()) == 1544
    assert sum(row["checks"] for row in read(Path(stem + "-direct/results.json")).values()) == 576
    log = Path(stem + "-tests.log").read_text()
    assert "631 passed; 0 failed" in log and "signed_scan_checks_both_extrema_and_the_scalar_tail ... ok" in log
    aligned = {}
    for stage in ("packing", "arithmetic"):
        where = Path(stem + "-aligned-" + stage)
        if not (where / "results.json").is_file():
            continue
        result = read(where / "results.json")
        assert result["plan_sha256"] == digest(where / "plan.json")
        assert result["observation_sha256"] == digest(where / "observations.jsonl")
        aligned[stage] = result["cases"]
    lines = [
        f"Compared {data['baseline'][:10]} with {data['candidate'][:10]} against strict "
        "Clang 23.1.4 on Apple M3. Each case and boundary uses 48 balanced matched blocks. "
        "All 30 benchmarks qualified from source and decoded forms. Passed 631 focused tests, "
        "576 independent signed-window checks, and 1,544 linked replay checks. "
        "Both lane widths also test outliers after a nonnegative first pack and the existing signed path.", "",
        "Packing first tests one group with an unsigned peak. On success it uses unsigned peaks "
        "for the remaining complete groups. A later miss checks the exact signed extrema from "
        "the private packed bank. When the first group misses, the signed pack handles the remainder. "
        "Saturation endpoints lie outside the admitted signed magnitude cap. The original scalar "
        "tail checks and checked replay still handle their usual cases.", "",
        "| Benchmark and size | Packed input bytes | Loop instructions per group | Reached packing instructions |",
        "| --- | ---: | ---: | ---: |",
    ]
    for case in facts:
        name, size = case.split("/")
        a, b = (trace[case][role] for role in "AB")
        f = facts[case]
        low, high = (f[key]["instructions"] for key in ("baseline", "candidate"))
        assert (a["grid_begin"], a["grid_bytes"], a["pack_bytes"]) == (b["grid_begin"], b["grid_bytes"], b["pack_bytes"])
        lines.append(f"| {NAMES[name]}, {size} | {a['pack_bytes']:,} | {low} → {high} | "
                     f"{a['instructions']:,} → {b['instructions']:,} |")
    lines.extend(["", "The reached traces verify the same raw source byte addresses and the same "
                  "packed output bytes in both builds.", "", "## Matched stencil timings", ""])
    cols = ("Benchmark and size", "Boundary", "Primary Mech/C and speedup", "Fixed 0x2e00", "Fixed 0x2e80",
            *(f"Matched {stage} loop addresses" for stage in aligned))
    lines.extend(["| " + " | ".join(cols) + " |", "| " + " | ".join("---" for _ in cols) + " |"])
    for case in sorted(facts, key=lambda name:-data["whole"]["cases"][name]["candidate"]["ratio"]):
        name, size = case.split("/")
        for lane, label in TIMES:
            row = [data[lane]["cases"][case]]
            row += [timed["alternate"][f"{case}/{lane}/{pad}"]["ratios"] for pad in ("2e00", "2e80")]
            row += [table[lane + "/" + case] for table in aligned.values()]
            lines.append("| " + " | ".join((f"{NAMES[name]}, {size}", label, *map(comparison, row))) + " |")

    path = Path(stem + "-layout-stratified.json")
    if path.is_file():
        lines.extend(["", "## Equal weight across the three matched entry placements", "",
                      "| Case | Boundary | Speedup and 95% interval |", "| --- | --- | --- |"])
        for name, row in read(path).items():
            case, size, lane = name.split("/")
            low, high = map(speedup, row["ci95"])
            lines.append(f"| {NAMES[case]}, {size} | {dict(TIMES)[lane]} | "
                         f"{speedup(row['ratio'])} ({low} to {high}) |")
    lines.extend(["", "## Full optimization set", "", *aggregate(data), "", *make_table(data)])
    if selection.is_file():
        holdout = verified(Path(stem + "-holdout-matched"), selection, holdout=True)
        lines.extend(["", "## Frozen holdout", "", *aggregate(holdout), "", *make_table(holdout)])
    return lines, selection.is_file()


def archive(stem, report, chosen, extra=None):
    paths = {report.name: report}
    extra = extra or (
        "staged-packed-magnitude-edit.py", "staged-signed-peaks-tests.py",
        "audit_staged_packed_magnitude.py", "report_staged_signed_peaks.py",
        "trace_checked_word_planes.py", "trace_batched_halfword_validation.py",
        "audit_deinterleaved_halfword_packs.py", "compare_halfword_pack_placement.py",
        "verify_paired_widened_window_stores.py", "verify_checked_word_planes.py",
        "summarize_even_column_layouts.py", stem + ".patch",
    )
    paths.update({name: Path(name) for name in extra})
    edit = Path(stem + "-edit.py")
    if edit.is_file():
        paths[edit.name] = edit
    interval = report.with_name(stem + "-intervals.md")
    if interval.is_file():
        paths[interval.name] = interval
    retained = {"commit", "driver-link.json", "emitted.json", "pack-trace.json", "timed.json",
                "qualification.json", "plan.json", "observations.jsonl", "results.json", "holdout.json",
                "scope.json", "stock-profile.json"}
    for path in Path.cwd().glob(stem + "-*"):
        if path.is_file() and path.suffix in (".log", ".json") and not path.name.endswith("-archive.log"):
            paths[path.name] = path
        if path.is_dir():
            for entry in path.iterdir():
                if entry.is_file() and (entry.name in retained or path.name.endswith("-proof") and entry.suffix == ".asm"):
                    paths[str(entry.relative_to(Path.cwd()))] = entry
    bundle = report.with_name(stem + ("-evidence.tar.gz" if chosen else "-diagnostic.tar.gz"))
    with tarfile.open(bundle, "w:gz", compresslevel=4) as tar:
        for name, path in sorted(paths.items()):
            tar.add(path, arcname=name, recursive=False)
    with tarfile.open(bundle) as tar:
        assert len(tar.getmembers()) == len(paths)
        assert all(member.isfile() and tar.extractfile(member).read() == paths[member.name].read_bytes()
                   for member in tar.getmembers())
    print(bundle.name, len(paths), "verified members", digest(bundle))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--decision", required=True)
    args = parser.parse_args()
    lines, chosen = measure(args.stem)
    path = Path.cwd().parent / (args.stem + ("-timings.md" if chosen else "-trial.md"))
    path.write_text("\n".join(["# Staged range validation for packed stencil inputs", "", args.decision, "", *lines]) + "\n")
    archive(args.stem, path, chosen)
