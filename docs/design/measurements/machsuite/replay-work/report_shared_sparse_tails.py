"""Write and package the shared sparse row comparison."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_matched_iteration import make_table, speedup
from time_recovered_matrix import geomean


def ratio(result):
    return f"{result['baseline']['ratio']:.3f}× → {result['candidate']['ratio']:.3f}×"


def comparison(result):
    estimate = result["speedup"]
    lower, upper = map(speedup, estimate["ci95"])
    return f"{ratio(result)}, {speedup(estimate['ratio'])} ({lower} to {upper})"


def write_report(stem, decision):
    chosen = Path(stem + "-selection.json").is_file()
    report = Path.cwd().parent / (stem + ("-timings.md" if chosen else "-trial.md"))
    main = read(Path(stem + "-matched/results.json"))
    evidence = read(Path(stem + "-proof/emitted.json"))
    verified = read(Path(stem + "-proof/timed.json"))
    replay_path = Path(stem + "-replay/results.json")
    replays = sum(row["cases"] for row in read(replay_path).values())
    assert replays == 684 and len(evidence) == 3
    assert len(verified["primary"]) == 6 and len(verified["alternate"]) == 12
    assert "630 passed; 0 failed" in Path(stem + "-tests-summary.log").read_text()
    base = main["baseline"][:10]
    candidate = main["candidate"][:10]
    lines = [
        "# Shared sparse row tails", "", decision, "",
        f"Compared {base} and {candidate} against strict Clang 23.1.4 C on Apple M3 with 48 matched blocks per case and boundary.",
        "Only the three CRS SpMV workers changed. All 30 optimization cases matched C in source and decoded form.",
        f"All 630 focused tests and {replays} linked output, failure-origin and retry checks passed.", "",
        "Both row spans are admitted before the first vector products. Two absolute cursors advance until "
        "either row ends. The longer row finishes its original ordered fold, and the compiler stores the "
        "two disjoint outputs together. A declined key check abandons the private result and replays the original source.", "",
        "| Size | Reached instructions | Branches | Branches to recovery | Paired stores |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    for case, evidence_row in sorted(evidence.items()):
        fields = ("instructions", "branches", "key_checks", "paired_stores")
        changes = [f"{evidence_row['A']['counts'][key]:,} → {evidence_row['B']['counts'][key]:,}" for key in fields]
        lines.append("| " + " | ".join((case.split("/")[-1], *changes)) + " |")
    timed = list(verified["primary"].values()) + [row["layout"] for row in verified["alternate"].values()]
    same_prefix = sum(row["leaves"]["A"]["paired_prefix_guard"] == row["leaves"]["B"]["paired_prefix_guard"] for row in timed)
    lines += ["", f"The exact paired-prefix guard address matches in {same_prefix} of {len(timed)} compared links. "
              "The leaf grows from 540 to 624 bytes and has no steady stack accesses. "
              "The trace verifies spans, control flow, store counts and reached arithmetic counts. Linked checks verify the result bits.",
              "", "## Changed cases", "",
              "| Size | Boundary | Primary Mech/C and speedup interval | Offset 0x2e00 | Offset 0x2e80 |",
              "| --- | --- | ---: | ---: | ---: |"]
    for case in sorted(evidence, key=lambda name: main["whole"]["cases"][name]["candidate"]["ratio"], reverse=True):
        for lane, name in (("whole", "Complete call"), ("entry", "Compiled entry")):
            primary = main[lane]["cases"][case]
            alt = [verified["alternate"][case + "/" + lane + "/" + off]["ratios"] for off in ("2e00", "2e80")]
            lines.append("| " + " | ".join((case.split("/")[-1], name, comparison(primary), *map(comparison, alt))) + " |")
    census = read(Path(stem + "-profile-census.json"))
    sites = {role: [rows[0] for pair in census.values() for rows in pair[role].values()]
             for role in ("A", "B")}
    assert {row["site"] for row in sites["A"]} == {"0x130"}
    assert {row["site"] for row in sites["B"]} == {"0x11c"}
    spans = []
    for rows in sites.values():
        shares = [row["share"] for row in rows]
        spans.append(f"{min(shares):.1%}–{max(shares):.1%}")
    lines.extend([
        "", "## Where execution samples went", "",
        f"Across all three sizes and two sampling intervals, the most sampled leaf instruction moved from "
        f"the prefix key branch ({spans[0]} of entry samples) to the second row's paired prefix key load "
        f"({spans[1]}). The prefix still loads the same keys. These are sample shares.",
    ])
    stages = Path(stem + "-complete-stages-stock")
    if (stages / "results.json").is_file():
        marked = read(stages / "results.json")
        assert marked["plan_sha256"] == digest(stages / "plan.json")
        assert marked["observations_sha256"] == digest(stages / "observations.jsonl")
        lines.extend([
            "", "## Stock CRS complete-call stage diagnostic", "",
            "A separate 48-block run per placement adds a clock read before entry to both Mech workers. "
            "Their compiled root addresses and leaf and guard locations match within each pair. The "
            "instrumented leaf links have different absolute addresses from the uninstrumented links. "
            "The C control is unchanged. These comparisons are diagnostic.",
            "", "| Entry offset | Marked complete-call Mech/C | Entry time change as a share of old complete call, 95% interval |",
            "| --- | ---: | ---: |",
        ])
        for offset, row in marked["results"].items():
            phase = row["phases"]["entry"]
            lo, hi = phase["ci95"]
            lines.append(f"| 0x{offset} | {comparison(row['ratios'])} | {phase['change']:+.1%} ({lo:+.1%} to {hi:+.1%}) |")
        lines.extend(["", "In both marked comparisons, the effect was in compiled entry. The binding and reclamation "
                          "intervals include zero. The sign differs between the two placements. This leaves the cause of "
                          "the uninstrumented stock losses unresolved."])
    if not chosen:
        lines.extend(["", "## All 30 optimization cases", ""])
        for lane, name in (("whole", "Complete call"), ("entry", "Compiled entry")):
            values = main[lane]["cases"].values()
            a, b, gain = [geomean(v[key]["ratio"] for v in values) for key in ("baseline", "candidate", "speedup")]
            counts = [sum(v[key]["ci95"][1] < 1 for v in values) for key in ("baseline", "candidate")]
            lines.append(f"{name} geometric mean {a:.3f}× → {b:.3f}× ({speedup(gain)}). "
                         f"Upper 95% bound below 1× in {counts[0]}/30 → {counts[1]}/30.")
        counts = [sum(all(main[lane]["cases"][case][key]["ci95"][1] < 1 for lane in ("whole", "entry"))
                      for case in main["whole"]["cases"]) for key in ("baseline", "candidate")]
        lines.extend([f"Both boundaries {counts[0]}/30 → {counts[1]}/30.", "", *make_table(main)])
    with report.open("a" if chosen else "w") as out:
        out.write(("\n\n" if chosen else "") + "\n".join(lines) + "\n")

    files = {report.name: report}
    intervals = report.with_name(stem + "-intervals.md")
    if intervals.is_file():
        files[intervals.name] = intervals
    for name in ("audit_shared_sparse_tails.py", "verify_shared_sparse_recovery.py",
                 "profile_published_sparse.py", "measure_sparse_complete_parts.py", "report_shared_sparse_tails.py"):
        files[name] = Path(name)
    patch = Path(stem + ".patch")
    files[patch.name] = patch
    for item in Path.cwd().glob(stem + "-*"):
        if item.is_file() and item.suffix in (".json", ".jsonl", ".log", ".py"):
            if not item.name.endswith("-archive.log"):
                files[item.name] = item
    for section in ("proof", "compiler", "matched", "placement-*", "qualified", "replay",
                    "holdout-qualified", "holdout-matched", "profile", "complete-stages-stock"):
        for folder in Path.cwd().glob(stem + "-" + section):
            for item in folder.rglob("*"):
                if not item.is_file() or "compact_runtime" in item.parts:
                    continue
                summary = item.name in (
                    "plan.json", "observations.jsonl", "results.json", "qualification.json",
                    "timed.json", "emitted.json", "commit", "provenance.json", "driver-link.json",
                )
                if summary and folder.name.endswith("qualified") and item.parent != folder:
                    continue
                if summary or (section in ("proof", "profile") and item.suffix == ".asm"):
                    files[str(item.relative_to(Path.cwd()))] = item
    bundle = report.with_name(stem + ("-evidence.tar.gz" if chosen else "-diagnostic.tar.gz"))
    with tarfile.open(bundle, "w:gz", compresslevel=4) as out:
        for name, file in sorted(files.items()):
            out.add(file, arcname=name, recursive=False)
    with tarfile.open(bundle) as archive:
        assert len(archive.getmembers()) == len(files)
        for member in archive.getmembers():
            assert member.isfile() and archive.extractfile(member).read() == files[member.name].read_bytes()
    print(bundle.name, len(files), "verified members", digest(bundle))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--decision", required=True)
    args = parser.parse_args()
    write_report(args.stem, args.decision)
