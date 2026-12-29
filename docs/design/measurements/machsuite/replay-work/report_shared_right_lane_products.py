"""Record an ordered Backprop dot-loop comparison and verify its evidence bundle."""
from argparse import ArgumentParser
from pathlib import Path
from statistics import geometric_mean
import subprocess
import sys
import tarfile

from recover_workers import digest, read
from report_matched_iteration import make_table, speedup

cli = ArgumentParser(description=__doc__)
cli.add_argument("trial")
cli.add_argument("parent")
cli.add_argument("--decision")
cli.add_argument("--end-relative", action="store_true")
cli.add_argument("--packed-stores", action="store_true")
cli.add_argument("--carried-bands", action="store_true")
cli.add_argument("--outlined-column", action="store_true")
args = cli.parse_args()
trial, parent = args.trial, args.parent
run = Path(trial + "-matched")
result = read(run / "results.json")
sizes = ("small", "stock", "large")
lanes = (("whole", "Complete call"), ("entry", "Compiled entry"))


def row(data):
    a, b, gain = (data[role] for role in ("baseline", "candidate", "speedup"))
    lo, hi = map(speedup, gain["ci95"])
    return (f"{a['ratio']:.3f}× → {b['ratio']:.3f}×",
            f"{speedup(gain['ratio'])} ({lo} to {hi})", f"{b['ci95'][1]:.6f}×")


def overview(data):
    for role in ("baseline", "candidate"):
        counted = {}
        details = []
        for key, label in lanes:
            values = data[key]["cases"]
            ratios = [v[role]["ratio"] for v in values.values()]
            counted[key] = {k for k, v in values.items() if v[role]["ci95"][1] < 1}
            details.append(f"{label} {geometric_mean(ratios):.3f}× ({len(counted[key])}/{len(values)})")
        n = len(counted["whole"] & counted["entry"])
        print(role, ", ".join(details), f"both {n}/{len(ratios)}")


title = "Backprop shared end-relative dot offset" if args.end_relative else "Backprop four-row shuffle scheduling comparison"
mechanism = (
    "Five packed input loads use one byte offset. The negative offset reaches zero after the last full pair. "
    "The five loop bodies execute 19 instead of 21 instructions. "
    "The same indexed multiplies and ordered additions remain, with no loop stack accesses."
    if args.end_relative else
    "The optimizer emits four input shuffles followed by four indexed multiplications. "
    "The five changed loops keep 21 instructions and share one right-hand load across four rows. "
    "Each row accumulates the two products in source order. Root code and stack sizes are unchanged."
)
if args.packed_stores:
    title = "Backprop packed dot result stores"
    mechanism = (
        "Complete single-column bands keep all four ordered dot results in two adjacent SIMD packs. "
        "An address calculation and a paired store replace the nine-instruction scalar store sequence. "
        "The five dot loops retain the 21-instruction schedule, with the original arithmetic and load order."
    )
if args.carried_bands:
    title = "Backprop carried single-column bands"
    mechanism = (
        "The compiler dispatches on one output column before traversal and carries the input and output pointers "
        "across full bands of four rows. Each publication writes two vector packs to that output pointer. "
        "The paired dot arithmetic is preserved. One of the five loops reloads a spilled source pointer."
    )
if args.outlined_column:
    title = "Backprop outlined column products"
    mechanism = (
        "The caller admits the views and allocates the private result before the selected column product "
        "calls a shared internal Cranelift leaf. "
        "The leaf carries input and output cursors, uses the existing ordered four-row dots and stores the two result packs together. "
        "Its register allocation is independent of the main compiled function."
    )
head = [
    "# " + title,
    "",
    f"Compared `{result['baseline'][:10]}` and `{result['candidate'][:10]}` with strict Clang 23.1.4 C on Apple M3.",
    "",
    mechanism,
    "",
    "| Size | Boundary | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |",
    "| --- | --- | ---: | ---: | ---: |",
]
for size in sizes:
    key = "backprop/" + size
    for lane, label in lanes:
        head.append("| " + " | ".join((size, label, *row(result[lane]["cases"][key]))) + " |")
print("\n".join(head[6:]))
overview(result)
head += [
    "",
    "## Separate entry-placement checks",
    "",
    "| Size | Boundary | Offset | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |",
    "| --- | --- | --- | ---: | ---: | ---: |",
]
for size in sizes:
    path = Path(trial + "-placement-" + size, "results.json")
    if not path.is_file():
        continue
    diagnostic = read(path)
    for lane, label in lanes:
        for offset, values in diagnostic[lane]["placement"].items():
            line = "| " + " | ".join((size, label, "0x" + offset, *row(values))) + " |"
            print(line)
            head.append(line)
dot_placement = Path(trial + "-dot-loop-placement")
if (dot_placement / "results.json").is_file():
    diagnostic = read(dot_placement / "results.json")
    assert diagnostic["plan_sha256"] == digest(dot_placement / "plan.json")
    assert diagnostic["observations_sha256"] == digest(dot_placement / "observations.jsonl")
    assert len(diagnostic["cases"]) == 6
    head += [
        "",
        "## Matching the most-sampled dot loop",
        "",
        "This diagnostic aligns the first dot loop's executed address by changing only Mach-O text alignment and link padding. "
        "It checks each timed loop word and keeps the samples separate.",
        "",
        "| Size | Boundary | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |",
        "| --- | --- | ---: | ---: | ---: |",
    ]
    for size in sizes:
        for lane, label in lanes:
            values = diagnostic["cases"][lane + "/backprop/" + size]
            line = "| " + " | ".join((size, label, *row(values))) + " |"
            print(line)
            head.append(line)
warm_profile = Path(trial + "-warm-profile/attribution.json")
if warm_profile.is_file():
    profiles = read(warm_profile)
    assert len(profiles) == 8
    head += [
        "",
        "## Warm entry profiles",
        "",
        "The profilers run the exact measured loop instructions at the primary entry addresses. "
        "Shares describe sampled instruction locations and cannot isolate instruction latency.",
        "",
        "| Size | Sampling period (µs) | Dot-loop share | Backedge samples |"
        + (" Column leaf share |" if args.outlined_column else ""),
        "| --- | ---: | ---: | ---: |" + (" ---: |" if args.outlined_column else ""),
    ]
    for size in ("stock", "large"):
        for period in (173, 277):
            a, b = [profiles[f"{size}/{role}/{period}"] for role in "AB"]
            share = f"{a['ordered_dot_share']:.2%} → {b['ordered_dot_share']:.2%}"
            backedges = [sum(g["op_samples"].get("cbnz", 0) for g in arm["dot_loops"]) for arm in (a, b)]
            leaf = f" {b['column_leaf_share']:.2%} |" if args.outlined_column else ""
            head.append(f"| {size} | {period} | {share} | {backedges[0]} → {backedges[1]} |" + leaf)
if not args.decision:
    raise SystemExit(0)

test_count = 630 if args.outlined_column else 629
assert f"{test_count} passed; 0 failed;" in Path(trial + "-tests-summary.log").read_text()
tests = Path(trial + "-tests.log").read_text()
assert "ordered_four_row_streams_preserve_rounding_and_nan_operand_order ... ok" in tests
if args.outlined_column:
    assert "outlined_column_dot_leaf_preserves_order_and_exact_bands ... ok" in tests
assert sum(len(v) for v in read(Path(trial + "-recovery/results.json")).values()) == 114
assert sum(len(v["workspace"]) for v in read(Path(trial + "-publication/results.json")).values()) == 114
assert len(read(Path(trial + "-qualified/qualification.json"))) == 30
audits = read(Path(trial + "-proof/timed.json"))
assert len(audits["primary"]) == 6 and len(audits["placements"]) == 12
selected = Path(trial + "-selection.json").is_file()
report = Path.cwd().parent / (trial + ("-timings.md" if selected else "-trial.md"))
head[4:4] = [
    args.decision, "",
    "Both boundaries use 48 interleaved blocks per case. Reference outputs, all 30 original and "
    f"decoded artifacts, {test_count} focused tests, 114 checked replays and 114 publication checks passed. Collecting "
    "the fixed-address samples separately keeps them out of the primary confidence intervals.",
    "",
]
if selected:
    with report.open("a") as out:
        out.write("\n## Backprop proof and placement evidence\n\n" + "\n".join(head[2:]) + "\n")
else:
    head += ["", "## All 30 optimization cases", "", *make_table(result), ""]
    report.write_text("\n".join(head))
archive = report.with_name(trial + ("-evidence.tar.gz" if selected else "-diagnostic.tar.gz"))
files = {report.name: report}
for name in (
    Path(__file__).name, "audit_shared_right_lane_products.py",
    "install_shared_right_lane_products.py", "check_shared_right_lanes_in_product_test.py",
    "audit_backprop_four_row_streams.py", "carried-gather-suffix-cursor-backprop-four-row-profile.json",
    "time_recovered_matrix.py", "check_sparse_placement.py", "recover_workers.py",
    "costed-square-leaves-focused-tests.py", "verify_backprop_square_recovery.py",
    "verify_backprop_publication.py", "report_matched_iteration.py", "report_intervals.py",
    *(("audit_shared_dot_offset.py", "install_shared_dot_byte_offset.py",
        "install_shared_dot_end_relative.py", "shared-dot-byte-offset.patch",
        "shared-dot-byte-offset-probe.log", "shared-dot-byte-offset-proof/large-A.asm",
        "shared-dot-byte-offset-proof/large-B.asm", "compare_backprop_hot_addresses.py",
        "align_macho_text.py", "profile_shared_offset_loss.py", "profile_backprop_regression.py",
        "profile_radix_hot_paths.py", "audit_backprop_output_stores.py") if args.end_relative else ()),
    *(("audit_packed_dot_result_stores.py", "install_packed_dot_result_stores.py",
        "shared-dot-end-relative-published-output-stores.json", "compare_backprop_hot_addresses.py",
        "align_macho_text.py", "profile_shared_offset_loss.py", "profile_backprop_regression.py",
        "profile_radix_hot_paths.py") if args.packed_stores else ()),
    *(("audit_carried_single_column_bands.py", "install_carried_single_column_bands.py",
        "install_packed_dot_result_stores.py", "shared-dot-end-relative-published-output-stores.json",
        "packed-dot-result-stores.patch", "profile_shared_offset_loss.py",
        "profile_backprop_regression.py", "profile_radix_hot_paths.py") if args.carried_bands else ()),
    *(("audit_outlined_column_products.py", "install_outlined_column_products.py",
        "finish_outlined_column_products.py", "profile_outlined_column_products.py",
        "profile_backprop_regression.py", "profile_radix_hot_paths.py") if args.outlined_column else ()),
):
    path = Path(name)
    if path.is_file():
        files[name] = path
for p in Path(".").glob(trial + "-*"):
    if p.is_file() and p.suffix in (".log", ".patch", ".json") and not p.name.endswith("-archive.log"):
        files[p.name] = p
    if p.is_dir() and p.name not in (trial + "-initial-qualification", trial + "-initial-build"):
        for file in p.rglob("*"):
            if not file.is_file() or "compact_runtime" in file.parts:
                continue
            if (file.name in ("commit", "entry.o", "samples-173.txt", "samples-277.txt")
                or file.suffix in (".json", ".jsonl", ".asm")):
                rel = file.relative_to(p)
                if p.name.endswith(("-qualified", "-probe-objects")) and len(rel.parts) > 1:
                    if rel.parts[0] != "backprop" or p.name.endswith("-holdout-qualified"):
                        continue
                if file.name == "entry.o" and "backprop" not in file.parts and "placement" not in p.name:
                    continue
                files[str(file)] = file
if selected:
    interval_file = report.with_name(trial + "-intervals.md")
    files[interval_file.name] = interval_file
with tarfile.open(archive, "w:gz", compresslevel=4) as bundle:
    for name, file in sorted(files.items()):
        bundle.add(file, arcname=name, recursive=False)
with tarfile.open(archive) as bundle:
    assert len(bundle.getmembers()) == len(files)
    for member in bundle.getmembers():
        assert member.isfile() and bundle.extractfile(member).read() == files[member.name].read_bytes()
print(archive.name, len(files), "verified members", digest(archive))
