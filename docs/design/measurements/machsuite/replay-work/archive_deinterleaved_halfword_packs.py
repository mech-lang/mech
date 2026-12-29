"""Preserve the checked pack comparison and its separately controlled layouts."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_matched_iteration import make_table, speedup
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
    assert "630 passed; 0 failed" in Path(stem + "-tests-summary.log").read_text()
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
        "# Checked integer input packing", "", decision, "",
        f"Compared {data['baseline'][:10]} and {data['candidate'][:10]} with strict Clang 23.1.4 C on Apple M3.",
        "Both timing boundaries use 48 interleaved blocks at each size.",
        "The placement diagnostics have their own fixed schedules and confidence intervals.", "",
        "All 30 cases matched the C outputs from source and decoded artifacts. "
        "630 focused compiler tests, 37 Cranelift AArch64 tests, 1,544 linked recovery checks "
        "and 576 independently checked signed and nonnegative window calls passed.", "",
        "The first full test run recorded an intermittent retained-map work-budget failure. "
        "The complete serial rerun passed on the same executable.", "",
        "Four ARM structure loads extract low and upper halfwords from 32 immutable I64 words. "
        "The low halves are written directly to the private packed bank. The fast path checks "
        "the original upper bits and the proved nonnegative cap. The original signed scan resumes "
        "at the first group that needs it. Input and result sizes, arithmetic and replay semantics are preserved.", "",
        "| Size | Packing-loop instructions | Signed-loop instructions | Numerical-loop instructions | Leaf bytes by disassembly |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    for case, rec in sorted(facts.items()):
        before, after = (rec["baseline"]["instructions"], rec["candidate"]["instructions"])
        count = rec["arithmetic"]
        sizes = [4 * len(rec["leaf_words"][role]) for role in "AB"]
        lines.append(f"| {case.split('/')[-1]} | {before} → {after} | {rec['signed']['instructions']} | "
                     f"{count['A']['instructions']} → {count['B']['instructions']} | {sizes[0]} → {sizes[1]} |")
    profiles = read(Path(stem + "-phase-census.json"))
    lines += ["", "## Stock and scaled-size profiles", "",
              "| Size | Previous pack share at both periods | Trial pack share at both periods |",
              "| --- | ---: | ---: |"]
    for case, prof in sorted(profiles.items()):
        groups = [", ".join(f"{row['packing_share']:.1%}" for row in prof[role].values()) for role in "AB"]
        lines.append("| " + " | ".join((case.split("/")[-1], *groups)) + " |")
    lines += ["", "The sampling executables use the same numerical machine words as both measured workers. "
              "Instruction samples in the new scan concentrate at the four-way loads, their dependent stores, "
              "the reduction of the upper bits and the vector-to-integer guard transfer.", ""]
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
    if not chosen:
        lines += ["", "## All 30 optimization cases", ""]
        for lane, name in (("whole", "Complete call"), ("entry", "Compiled entry")):
            rows = data[lane]["cases"].values()
            prior, new, gain = [geomean(v[key]["ratio"] for v in rows) for key in ("baseline", "candidate", "speedup")]
            count = sum(v["candidate"]["ci95"][1] < 1 for v in rows)
            lines.append(f"{name} geometric mean {prior:.3f}× → {new:.3f}×, {speedup(gain)}. "
                         f"{count}/30 trial cases have an upper 95% bound below 1×.")
        lines.extend(["", *make_table(data)])
    with report.open("a" if chosen else "w") as doc:
        doc.write(("\n\n" if chosen else "") + "\n".join(lines) + "\n")

    files = {report.name: report}
    intervals = report.with_name(stem + "-intervals.md")
    if intervals.is_file():
        files[intervals.name] = intervals
    for name in ("audit_deinterleaved_halfword_packs.py", "run_existing_native_checks.py",
                 "compare_halfword_pack_placement.py", "align_macho_text.py",
                 "archive_deinterleaved_halfword_packs.py", "profile_deinterleaved_halfword_packs.py"):
        files[name] = Path(name)
    for file in Path.cwd().glob(stem + "-*"):
        if file.is_file() and file.suffix in (".json", ".jsonl", ".log", ".patch", ".py"):
            if not file.name.endswith("-archive.log"):
                files[file.name] = file
    patch = Path(stem + ".patch")
    files[patch.name] = patch
    for pattern in ("compiler", "proof", "matched", "placement-*", "aligned-*", "direct", "replay",
                    "qualified", "holdout-qualified", "holdout-matched", "window-profile"):
        for group in Path.cwd().glob(stem + "-" + pattern):
            for file in group.rglob("*"):
                if not file.is_file() or "compact_runtime" in file.parts:
                    continue
                record = file.name.endswith("executed-shares.json") or file.name in ("plan.json", "results.json", "observations.jsonl", "qualification.json",
                                       "emitted.json", "timed.json", "driver-link.json", "provenance.json", "commit")
                if record and group.name.endswith("qualified") and file.parent != group:
                    continue
                if record or (group.name.endswith("-proof") and file.suffix == ".asm"):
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
