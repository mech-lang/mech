"""Publish the paired timing, generated-code and recovery receipts."""
from argparse import ArgumentParser
from pathlib import Path

from recover_workers import digest, read
from report_even_column_bands import aggregate, comparison
from report_matched_iteration import make_table, speedup, verified
from report_staged_signed_peaks import archive

parser = ArgumentParser(description=__doc__)
parser.add_argument("stem")
parser.add_argument("--decision", required=True)
args = parser.parse_args()
stem = args.stem
selection = Path(stem + "-selection.json")
chosen = selection.is_file()
matched = Path(stem + "-matched")
data = verified(matched, selection) if chosen else read(matched / "results.json")
proof = Path(stem + "-proof")
facts = read(proof / "emitted.json")
timed = read(proof / "timed.json")
assert len(timed["primary"]) == 6 and len(timed["alternate"]) == 12
assert len(read(Path(stem + "-qualified/qualification.json"))) == 30
assert sum(read(Path(stem + "-replay/results.json")).values()) == 1544
direct = read(Path(stem + "-direct/results.json"))
assert sum(row["checks"] for row in direct.values()) == 360
assert sum(row["changed"] for row in direct.values()) == 20
assert "631 passed; 0 failed" in Path(stem + "-tests.log").read_text()
aligned_path = Path(stem + "-aligned-arithmetic")
aligned = read(aligned_path / "results.json")
assert aligned["plan_sha256"] == digest(aligned_path / "plan.json")
assert aligned["observation_sha256"] == digest(aligned_path / "observations.jsonl")
strata = read(Path(stem + "-layout-stratified.json"))

lines = [
    f"# Paired stencil boundary copies at {data['candidate'][:10]}", "", args.decision, "",
    f"Compared with fresh samples of {data['baseline'][:10]} and strict Clang 23.1.4 C "
    "on Apple M3. Each case and timing boundary uses 48 balanced triplets.",
    "",
    "The compiler copies long contiguous boundary runs in two pairs of raw SIMD "
    "loads and stores per iteration. It retains the two-word and scalar tails. "
    "The loop proof uses the same checked immutable input span, private result, "
    "interior pack and arithmetic. Three of 30 optimization workers changed.", "",
    "Source and decoded artifacts qualified for all 30 cases. Verified 631 focused "
    "native tests, 360 independent signed and asymmetric window checks, and 1,544 "
    "linked output and recovery checks. The witness follows the exact native "
    "instructions and compares every boundary address and final output word.", "",
    "| Stencil 3D size | Cells copied in pairs | Reached instructions | "
    "Branches | Boundary loads |",
    "| --- | ---: | ---: | ---: | ---: |",
]
for case, fact in facts.items():
    before, after = (fact["counts"][role] for role in "AB")
    values = [f"{before[key]:,} → {after[key]:,}"
              for key in ("instructions", "branches", "copy_loads")]
    lines.append("| " + " | ".join([case.split('/')[1],
                     f"{fact['bulk_copy_cells']:,}", *values]) + " |")
lines.extend([
    "", "Counts cover the reached numerical leaf, including the unchanged pack. The "
    "wide memory traffic and ordered arithmetic remain exact.", "",
    "| Size | Boundary | Primary Mech/C and speedup | Fixed entry 0x2e00 | "
    "Fixed entry 0x2e80 | Matched arithmetic loop start |",
    "| --- | --- | --- | --- | --- | --- |",
])
for lane, label in (("entry", "Compiled entry"), ("whole", "Complete call")):
    for case in sorted(facts, key=lambda case: -data[lane]["cases"][case]["candidate"]["ratio"]):
        rows = [data[lane]["cases"][case]]
        rows.extend(timed["alternate"][f"{case}/{lane}/{pad}"]["ratios"]
                    for pad in ("2e00", "2e80"))
        rows.append(aligned["cases"][lane + "/" + case])
        lines.append("| " + " | ".join([case.split("/")[1], label, *map(comparison, rows)]) + " |")
lines += [
    "", "Each matched entry layout contributes equal weight to this diagnostic. "
    "The resampling preserves the triplets within each layout.", "",
    "| Size | Boundary | Speedup and 95% interval |", "| --- | --- | --- |",
]
for case, row in strata.items():
    _, size, lane = case.split("/")
    low, high = map(speedup, row["ci95"])
    lines.append(f"| {size} | {'Compiled entry' if lane == 'entry' else 'Complete call'} "
                 f"| {speedup(row['ratio'])} ({low} to {high}) |")
full = read(Path(stem + "-all-layouts.json"))
lines += ["", "## All four preplanned placements", "",
          "This diagnostic weights each placement equally, including the matched interior loop. "
          "Each resample stays paired within its placement.", "",
          "| Size | Boundary | Speedup and 95% interval |", "| --- | --- | --- |"]
for case, row in full.items():
    assert row["layouts"] == 4
    _, size, lane = case.split("/")
    low, high = map(speedup, row["ci95"])
    lines.append(f"| {size} | {'Compiled entry' if lane == 'entry' else 'Complete call'} "
                 f"| {speedup(row['ratio'])} ({low} to {high}) |")
lines += ["", "## Optimization set", "", *aggregate(data), "", *make_table(data)]
if chosen:
    holdout = verified(Path(stem + "-holdout-matched"), selection, holdout=True)
    lines += ["", "## Frozen holdout", "", *aggregate(holdout), "", *make_table(holdout)]
target = Path.cwd().parent / (stem + ("-timings.md" if chosen else "-trial.md"))
target.write_text("\n".join(lines) + "\n")
archive(stem, target, chosen, extra=(
    stem + ".patch", "paired-stencil-edges-edit.py", "audit_paired_stencil_edges.py",
    "verify_paired_edge_copies.py", "trace_checked_word_planes.py",
    "trace_batched_halfword_validation.py",
    "verify_paired_widened_window_stores.py", "audit_deinterleaved_halfword_packs.py",
    "report_paired_stencil_edges.py", "compare_halfword_pack_placement.py",
    "summarize_even_column_layouts.py", "summarize_all_stencil_layouts.py",
))
