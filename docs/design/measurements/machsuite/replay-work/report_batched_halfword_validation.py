"""Preserve the checked pack comparison and its separately controlled layouts."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_even_column_bands import aggregate
from report_matched_iteration import make_table, speedup, verified as checked_result
from time_recovered_matrix import geomean


def ratio(row):
    return f"{row['baseline']['ratio']:.3f}× → {row['candidate']['ratio']:.3f}×"


def effect(row):
    bound = row["speedup"]
    return speedup(bound["ratio"]) + " (" + " to ".join(map(speedup, bound["ci95"])) + ")"


def archive(stem, decision):
    chosen = Path(stem + "-selection.json").is_file()
    label = "-evidence" if chosen else "-diagnostic"
    main = Path(stem + "-matched")
    emitted = Path(stem + "-proof/emitted.json")
    facts = read(emitted)
    verified = read(emitted.with_name("timed.json"))
    data = read(main / "results.json")
    assert data["plan_sha256"] == digest(main / "plan.json")
    assert data["observation_sha256"] == digest(main / "observations.jsonl")
    assert len(facts) == 3 and len(verified["primary"]) == 6 and len(verified["alternate"]) == 12
    assert "631 passed; 0 failed" in Path(stem + "-tests-summary.log").read_text()
    assert "37 passed; 0 failed" in Path(stem + "-cranelift-tests.log").read_text()
    assert len(read(Path(stem + "-qualified/qualification.json"))) == 30
    assert sum(read(Path(stem + "-replay/results.json")).values()) == 1544
    assert sum(row["checks"] for row in read(Path(stem + "-direct/results.json")).values()) == 576

    report = Path.cwd().parent / (stem + ("-timings.md" if chosen else "-trial.md"))
    aligned = {}
    for part in ("arithmetic", "packing"):
        alignment = Path(stem + "-aligned-" + part)
        receipts = read(alignment / "results.json")
        assert receipts["plan_sha256"] == digest(alignment / "plan.json")
        assert receipts["observation_sha256"] == digest(alignment / "observations.jsonl")
        aligned[part] = receipts["cases"]
    lines = [
        "# Packed halfword checks across groups", "", decision, "",
        f"Compared {data['baseline'][:10]} and {data['candidate'][:10]} with strict Clang 23.1.4 C on Apple M3.",
        "Both timing boundaries use 48 interleaved blocks at each size.",
        "The placement diagnostics have their own fixed schedules and confidence intervals.", "",
        "All 30 cases matched the C outputs from source and decoded artifacts. "
        "631 focused compiler tests, 37 Cranelift AArch64 tests, 1,544 linked recovery checks "
        "and 576 independently checked signed and nonnegative window calls passed.", "",
        "Four structure loads extract the low and upper halfwords from 32 immutable I64 words. "
        "Across up to four groups, SIMD carries the unsigned maximum of the low halfwords and the OR "
        "of the upper fields. The branch accepts the batch when the upper fields are zero and every low "
        "halfword is within the exact proved limit. A failed check reruns the existing signed scan "
        "starting at the current batch, overwriting speculative private stores before any use.", "",
        "| Size | Packing-loop instructions | Signed-loop instructions | Numerical-loop instructions | Leaf bytes by disassembly |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    for case, rec in sorted(facts.items()):
        before, after = (rec["baseline"]["instructions"], rec["candidate"]["instructions"])
        count = rec["arithmetic"]
        sizes = [4 * len(rec["leaf_words"][role]) for role in "AB"]
        lines.append(f"| {case.split('/')[-1]} | {before} → {after} | {rec['signed']['instructions']} | "
                     f"{count['A']['instructions']} → {count['B']['instructions']} | {sizes[0]} → {sizes[1]} |")
    reached = read(emitted.with_name("pack-trace.json"))
    lines.extend(["", "## Reached input packing", "",
                  "The interpreter steps the original machine instructions through the input packing check. "
                  "Both builds read the same I64 words once and write identical I16 words. The arithmetic "
                  "loop instruction counts stay fixed.", "",
                  "| Size | Read and written bytes | Issued instructions | Trial transfers from SIMD to scalar |",
                  "| --- | ---: | ---: | ---: |"])
    for case, record in sorted(reached.items()):
        a, b = record["A"], record["B"]
        assert a["groups"] == b["groups"]
        assert (a["grid_bytes"], a["pack_bytes"]) == (b["grid_bytes"], b["pack_bytes"])
        lines.append(f"| {case.split('/')[-1]} | {b['grid_bytes']:,} read, {b['pack_bytes']:,} written | "
                     f"{a['instructions']:,} → {b['instructions']:,} | {b['to_scalar']:,} |")
    lines.extend(["", "The previous structure-load trial validated every 32 words. The new scan checks "
                  "at most 128 at once. The published compiler uses saturation and checks once at the end.", ""])
    profiles = read(emitted.with_name("stock-profile.json"))
    lines.extend(["", "## Matched stock machine-code profiles", "",
                  "| Sample group | Previous at 173 / 277 µs | Trial at 173 / 277 µs |",
                  "| --- | ---: | ---: |"])
    for description, key in (("Packing phase", "pack_samples"), ("Paired store in packing", "paired_store"),
                       ("Structure load in packing", "structure_load"), ("SIMD to scalar in packing", "transfer")):
        def shares(role):
            rows = [profiles[role + "/" + period] for period in ("173", "277")]
            return " / ".join(f"{row[key] / row['total']:.1%}" for row in rows)
        lines.append(f"| {description} | {shares('A')} | {shares('B')} |")
    lines.extend(["", "Both profiled numerical leaves reproduce the exact linked timing instructions. "
                  "The sample shares locate the remaining packing cost at the loads and their dependent "
                  "stores. Transfer samples are near zero at both periods.", ""])
    lines.extend(["", "## Timing and layout diagnostics", "",
                  "| Case | Boundary | Primary Mech/C | Primary speedup and 95% interval | "
                  "Offset 0x2e00 | Offset 0x2e80 | Matched arithmetic loop | Matched packing loop |",
                  "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |"])
    for case in sorted(facts):
        for lane, boundary in (("whole", "Complete call"), ("entry", "Compiled entry")):
            vals = data[lane]["cases"][case]
            layouts = [verified["alternate"][case + "/" + lane + "/" + pad]["ratios"] for pad in ("2e00", "2e80")]
            layouts.extend(aligned[part][lane + "/" + case] for part in ("arithmetic", "packing"))
            lines.append("| " + " | ".join((case.split("/")[-1], boundary, ratio(vals), effect(vals),
                                             *(ratio(v) + " " + effect(v) for v in layouts))) + " |")
    lines.extend(["", "## All 30 optimization cases", "", *aggregate(data), "", *make_table(data)])
    if chosen:
        holdout = checked_result(Path(stem + "-holdout-matched"), Path(stem + "-selection.json"), holdout=True)
        lines.extend(["", "## Frozen holdout", "", *aggregate(holdout), "", *make_table(holdout)])
    report.write_text("\n".join(lines) + "\n")
    files = {report.name: report}
    intervals = report.with_name(stem + "-intervals.md")
    if intervals.is_file():
        files[intervals.name] = intervals
    for name in ("audit_deinterleaved_halfword_packs.py", "run_existing_native_checks.py",
                 "compare_halfword_pack_placement.py", "align_macho_text.py",
                 "report_batched_halfword_validation.py", "trace_batched_halfword_validation.py",
                 "batch_halfword_validation.py", "checked-deinterleaved-packs-direct-oracle.py",
                 "profile_batched_halfword_validation.py", "profile_integer_windows.py",
                 "summarize_even_column_layouts.py"):
        files[name] = Path(name)
    for file in Path.cwd().glob(stem + "-*"):
        if file.is_file() and file.suffix in (".json", ".jsonl", ".log", ".patch", ".py"):
            if not file.name.endswith("-archive.log"):
                files[file.name] = file
    patch = Path(stem + ".patch")
    files[patch.name] = patch
    for pattern in ("compiler", "proof", "matched", "placement-*", "aligned-*", "direct", "replay",
                    "qualified", "holdout-qualified", "holdout-matched", "window-profile-*"):
        for group in Path.cwd().glob(stem + "-" + pattern):
            for file in group.rglob("*"):
                if not file.is_file() or "compact_runtime" in file.parts:
                    continue
                record = file.name.endswith("executed-shares.json") or file.name in ("plan.json", "results.json", "observations.jsonl", "qualification.json",
                                       "emitted.json", "pack-trace.json", "stock-profile.json", "timed.json", "driver-link.json", "provenance.json", "commit")
                if record and group.name.endswith("qualified") and file.parent != group:
                    continue
                if record or (group.name.endswith("-proof") and file.suffix == ".asm") or (
                    "-window-profile-" in group.name and file.suffix in (".asm", ".txt")):
                    files[str(file.relative_to(Path.cwd()))] = file
    archive = report.with_name(stem + label + ".tar.gz")
    with tarfile.open(archive, "w:gz", compresslevel=4) as bundle:
        for name, file in sorted(files.items()):
            bundle.add(file, arcname=name, recursive=False)
    with tarfile.open(archive) as bundle:
        assert len(bundle.getmembers()) == len(files)
        for member in bundle.getmembers():
            assert member.isfile() and bundle.extractfile(member).read() == files[member.name].read_bytes()
    print(archive.name, len(files), "verified members", digest(archive))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--decision", required=True)
    args = parser.parse_args()
    archive(args.stem, args.decision)
