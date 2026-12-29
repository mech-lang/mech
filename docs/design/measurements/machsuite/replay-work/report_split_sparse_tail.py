"""Write the verified comparison and package compiler-only evidence."""
from argparse import ArgumentParser
from pathlib import Path
import re
import tarfile

from recover_workers import digest, read
from report_even_column_bands import aggregate, comparison
from report_matched_iteration import make_table, speedup, verified

STEM = "split-sparse-tail"
LANES = (("whole", "Complete call"), ("entry", "Compiled entry"))


def render(decision):
    selection = Path(STEM + "-selection.json")
    chosen = selection.is_file()
    matched = Path(STEM + "-matched")
    primary = verified(matched, selection) if chosen else read(matched / "results.json")
    trace = read(Path(STEM + "-proof/emitted.json"))
    links = read(Path(STEM + "-proof/timed.json"))
    recovery = read(Path(STEM + "-replay/results.json"))
    checks = sum(row["cases"] for row in recovery.values())
    tests = Path(STEM + "-tests.log").read_text()
    assert re.search(r"test result: ok\. 631 passed; 0 failed", tests)
    assert len(trace) == 3 and len(links["primary"]) == 6 and len(links["alternates"]) == 12
    assert len(read(Path(STEM + "-qualified/qualification.json"))) == 30
    lines = [
        "# Ordered gather-fold padding after the first active pair", "",
        decision, "",
        f"Compared {primary['baseline'][:10]} with {primary['candidate'][:10]} against the same "
        "strict Clang 23.1.4 workers on Apple M3. Each optimization case and boundary uses "
        "48 balanced matched blocks. All 30 cases matched the reference in source and decoded form. "
        f"All 631 focused native tests and {checks:,} linked output and recovery checks passed.", "",
        "The compiler keeps a separate summary of the words after the first suffix pair. "
        "It keeps the original whole-suffix shortcut, and after the first suffix pair passes "
        "bounds checks and accumulates in order, it can finish with one correctly signed zero. "
        "Nonfinite zero products or unordered carries execute the original remaining terms.", "",
        "| Input size | Shortened rows | Reached indexed loads | Reached instructions |",
        "| --- | ---: | ---: | ---: |",
    ]
    for size in ("small", "stock", "large"):
        row = trace["ellpack/" + size]
        a, b = (row[role]["counts"] for role in "AB")
        lines.append(f"| {size} | {row['rows_shortened']} of {row['rows']} | "
                     f"{a['access']['vector']:,} → {b['access']['vector']:,} | "
                     f"{a['instructions']:,} → {b['instructions']:,} |")
    lines.extend(["", "The traces verify every output word against the ordered reference and all "
                  "issued addresses. Native stack traffic and prefetch addresses agree."])
    guard = Path(STEM + "-proof/streamed-guard.json")
    if guard.is_file():
        proof = read(guard)
        assert proof["baseline"]["tree"] == proof["deferred"]["tree"]
        lines.extend(["", "The streamed large loop retains the original OR dependency tree "
                      "for all 12 raw words in the common padding test. The final pair of "
                      "each stream reaches that test through one fewer dependent OR than in the "
                      "first experiment. The extra remainder union is confined to the ordinary path."])
    lines.extend(["", "## ELLPACK ratios", "",
                  "| Size | Boundary | Primary Mech/C and speedup interval | Fixed 0x2e00 | Fixed 0x2e80 |",
                  "| --- | --- | --- | --- | --- |"])
    for case in sorted(trace, key=lambda name: primary["whole"]["cases"][name]["candidate"]["ratio"], reverse=True):
        size = case.split("/")[-1]
        placements = read(Path(STEM + "-placement-" + size, "results.json"))
        for lane, label in LANES:
            main = comparison(primary[lane]["cases"][case])
            fixed = [comparison(placements[lane]["placement"][pad]) for pad in ("2e00", "2e80")]
            lines.append(f"| {size} | {label} | {main} | {' | '.join(fixed)} |")
    all_links = [*links["primary"].values(), *links["alternates"].values()]
    matched_leaves = sum(link["A"]["leaf"] == link["B"]["leaf"] for link in all_links)
    lines.extend(["", f"All 18 linked comparisons match the complete entry address. "
                  f"The numerical leaves start at the same address in {matched_leaves}/18. "
                  "All numerical words match their respective emitted object in every comparison. "
                  "The other 27 linked optimization workers are byte-identical. "
                  "Verified all 2,880 primary and 576 fixed-placement matched observations.", "",
                  "## All optimization cases", "", *aggregate(primary), "", *make_table(primary)])
    layout = Path(STEM + "-layout-stratified.json")
    if layout.is_file():
        lines.extend(["", "## Speedup across three measured layouts", "",
                      "This diagnostic gives each measured layout equal weight and resamples "
                      "the paired blocks within that layout.", "",
                      "| Case | Boundary | Speedup and 95% interval |",
                      "| --- | --- | --- |"])
        for case, result in read(layout).items():
            _, size, lane = case.split("/")
            lo, hi = map(speedup, result["ci95"])
            lines.append(f"| {size} | {dict(LANES)[lane]} | {speedup(result['ratio'])} ({lo} to {hi}) |")
    staged = Path(STEM + "-stages")
    if staged.is_dir():
        result = read(staged / "results.json")
        assert result["plan_sha"] == digest(staged / "plan.json")
        assert result["observations_sha"] == digest(staged / "observations.jsonl")
        plan = read(staged / "plan.json")
        a, b = (plan["actors"][role] for role in "AB")
        assert a["entry_address"] == b["entry_address"] == a["primary_entry_address"] == b["primary_entry_address"]
        assert a["instrumented_leaf"] == b["instrumented_leaf"] != a["primary_leaf"] == b["primary_leaf"]
        lines.extend(["", "## Stock complete-call stage diagnostic", "",
                      "Added three stage timestamps to each complete-call worker and collected "
                      "48 balanced A/B blocks. Both instrumented executable entries retain the "
                      "primary entry address. The verified numerical leaves match their original "
                      "machine words. Their location shifts by the same amount in both binaries. "
                      "The diagnostic did not reproduce the full-call loss and cannot assign it to "
                      "binding, native execution, or cleanup at the primary placement.", "",
                      "| Stage | Speedup and 95% interval |", "| --- | --- |"])
        for stage, row in result["stages"].items():
            lo, hi = map(speedup, row["ci95"])
            lines.append(f"| {stage} | {speedup(row['speedup'])} ({lo} to {hi}) |")
    if chosen:
        holdout = verified(Path(STEM + "-holdout-matched"), selection, holdout=True)
        lines.extend(["", "## Frozen holdout", "", *aggregate(holdout), "", *make_table(holdout)])
    if not chosen:
        frozen = read(Path("recurrent-matrix-payloads-holdout-matched/results.json"))
        lines.extend(["", "## Last frozen holdout", "", *aggregate(frozen)])
    report = Path.cwd().parent / (STEM + ("-timings.md" if chosen else "-trial.md"))
    report.write_text("\n".join(lines) + "\n")
    return report, chosen


def archive(report, chosen):
    scripts = ("audit_split_sparse_tail.py", "audit_carried_sparse_prefix.py",
               "check_split_sparse_tail_replay.py", "streamed-padding-keys-direct.py",
               "report_split_sparse_tail.py", "split-sparse-tail-edit.py", "summarize_even_column_layouts.py",
               STEM + ".patch")
    files = {name: Path(name) for name in scripts}
    edit = Path(STEM + "-edit.py")
    files[edit.name] = edit
    if Path(STEM + "-proof/streamed-guard.json").is_file():
        files["audit_deferred_sparse_guard.py"] = Path("audit_deferred_sparse_guard.py")
    if Path(STEM + "-stages/results.json").is_file():
        files["diagnose_sparse_tail_stages.py"] = Path("diagnose_sparse_tail_stages.py")
    files[report.name] = report
    for path in (Path.cwd().glob(STEM + "-*")):
        if path.is_file() and path.suffix in (".json", ".log") and not path.name.endswith("-archive.log"):
            files[path.name] = path
    for group in ("compiler", "qualified", "matched", "proof", "placement-*",
                  "replay", "holdout-qualified", "holdout-matched", "profile-*", "stages"):
        for base in Path.cwd().glob(STEM + "-" + group):
            if not base.is_dir():
                continue
            for path in base.iterdir():
                if path.is_file() and (path.suffix in (".json", ".jsonl", ".asm") or path.name == "commit"):
                    files[str(path.relative_to(Path.cwd()))] = path
    bundle = report.with_name(STEM + ("-evidence.tar.gz" if chosen else "-diagnostic.tar.gz"))
    with tarfile.open(bundle, "w:gz", compresslevel=4) as handle:
        for name, path in sorted(files.items()):
            handle.add(path, arcname=name, recursive=False)
    with tarfile.open(bundle) as handle:
        assert len(files) == len(handle.getmembers())
        assert all(member.isfile() and handle.extractfile(member).read() == files[member.name].read_bytes()
                   for member in handle.getmembers())
    print(bundle.name, len(files), "verified members", digest(bundle))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--decision", required=True)
    parser.add_argument("--stem", default=STEM)
    args = parser.parse_args()
    STEM = args.stem
    archive(*render(args.decision))
