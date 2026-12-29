"""Save the source proof, ratios and exact numerical-worker receipts."""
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
run = Path(stem + "-matched")
data = verified(run, selection) if chosen else read(run/"results.json")
proof = Path(stem + "-proof")
facts, timed = (read(proof / filename) for filename in ("emitted.json", "timed.json"))
assert len(timed["primary"]) == 6 and len(timed["alternate"]) == 12
assert sum(read(Path(stem + "-replay/results.json")).values()) == 1544
direct = read(Path(stem + "-direct/results.json"))
assert sum(row["checks"] for row in direct.values()) == 192
assert sum(row["changed"] for row in direct.values()) == 8
assert "631 passed; 0 failed" in Path(stem + "-tests.log").read_text()
p = Path(stem + "-aligned-arithmetic")
aligned = read(p/"results.json")
assert aligned["plan_sha256"] == digest(p/"plan.json")
assert aligned["observation_sha256"] == digest(p/"observations.jsonl")
rows = read(Path(stem + "-layout-stratified.json"))

title = f"# Rectangular integer stencil slabs at {data['candidate'][:10]}"
lines = [
    title, "", args.decision, "",
    f"Paired with freshly measured {data['baseline'][:10]} and strict Clang 23.1.4 C on Apple M3.",
    "All 30 cases qualified both original and decoded against the frozen C results. "
    "There are 631 focused tests, 192 independent signed and asymmetric window cases, "
    "and 1,544 linked output, bounds and recovery replays. The independent probes include "
    "both copy and literal boundary expressions and eight changed object forms.",
    "", "The compiler uses the proved axis strides to emit complete exterior slabs "
    "and nested interior loops. Each row is written in the original coordinate order. "
    "Packing, coefficients, source accounting and the checked recovery contract remain in effect.",
    "", "| Stencil 3D size | Outer predicates removed | Reached instructions in old predicate |",
    "| --- | ---: | ---: |",
]
for size in ("small", "stock", "large"):
    row = facts["stencil3d/" + size]["row_checks"]
    lines.append(f"| {size} | {row['removed_predicates']:,} | {row['instructions_before']:,} |")
lines.extend(["", "The candidate adds ordinary nested-loop controls and copies exterior slabs "
              "as contiguous wide words. The last column counts the removed predicates, "
              "independent of the added loop controls.", "",
              "| Stencil 3D size | Boundary | Primary Mech/C and speedup | Same entry 0x2e00 | "
              "Same entry 0x2e80 | Same arithmetic loop start |",
              "| --- | --- | --- | --- | --- | --- |"])
for lane, name in (("entry", "Compiled entry"), ("whole", "Complete call")):
    for size in sorted(("small", "stock", "large"),
                       key=lambda x: -data[lane]["cases"]["stencil3d/"+x]["candidate"]["ratio"]):
        case = "stencil3d/" + size
        primary = data[lane]["cases"][case]
        alternate = [timed["alternate"][f"{case}/{lane}/{pad}"]["ratios"] for pad in ("2e00", "2e80")]
        diagnostic = aligned["cases"][lane + "/" + case]
        lines.append("| " + " | ".join([size, name, *map(comparison,[primary,*alternate,diagnostic])]) + " |")
lines.extend(["", "The primary and alternate layouts each contribute equally to the following diagnostic.",
              "Sampling stays paired within each layout.", "",
              "| Stencil 3D size | Boundary | Speedup and 95% interval |",
              "| --- | --- | --- |"])
for case, row in rows.items():
    _, size, lane = case.split("/")
    lo, hi = map(speedup, row["ci95"])
    lines.append(f"| {size} | {'Compiled entry' if lane=='entry' else 'Complete call'} | "
                 f"{speedup(row['ratio'])} ({lo} to {hi}) |")
lines.extend(["", "## Optimization set", "", *aggregate(data), "", *make_table(data)])
if chosen:
    holdout = verified(Path(stem + "-holdout-matched"), selection, holdout=True)
    lines.extend(["", "## Frozen holdout", "", *aggregate(holdout), "", *make_table(holdout)])
target = Path.cwd().parent / (stem + ("-timings.md" if chosen else "-trial.md"))
target.write_text("\n".join(lines) + "\n")
archive(stem, target, chosen, extra=(
    stem + ".patch", stem + "-edit.py", "audit_rectangular_window_slabs.py",
    "verify_rectangular_window_slabs.py", "report_rectangular_window_slabs.py",
    "verify_paired_widened_window_stores.py", "audit_deinterleaved_halfword_packs.py",
    "audit_staged_packed_magnitude.py", "compare_halfword_pack_placement.py",
    "summarize_even_column_layouts.py",
))
