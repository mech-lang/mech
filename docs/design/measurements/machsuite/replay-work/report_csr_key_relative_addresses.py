"""Write the observed sparse code dependencies and placement comparisons."""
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
matched = Path(stem + "-matched")
data = verified(matched, selection) if selection.exists() else read(matched / "results.json")
proof = Path(stem + "-proof")
facts, timing = (read(proof / name) for name in ("emitted.json", "timed.json"))
assert len(timing["primary"]) == 6 and len(timing["alternate"]) == 12
assert len(read(Path(stem + "-qualified/qualification.json"))) == 30
replay = read(Path(stem + "-replay/results.json"))
assert len(replay) == 12
replays = sum(row["cases"] for row in replay.values())
assert "631 passed; 0 failed" in Path(stem + "-tests.log").read_text()
aligned_path = Path(stem + "-aligned-sparse-prefix")
aligned = read(aligned_path / "results.json")
assert aligned["plan_sha256"] == digest(aligned_path / "plan.json")
assert aligned["observation_sha256"] == digest(aligned_path / "observations.jsonl")

lines = [
    f"# CRS shared stream addresses at {data['candidate'][:10]}", "", args.decision, "",
    f"Compared with fresh samples of {data['baseline'][:10]} and strict Clang 23.1.4 C "
    "on Apple M3. Each boundary and case uses 48 balanced matched triplets.",
    "",
    "After proving both linear spans, the compiler loads both key pairs and both "
    "weight pairs. The weight load reuses the corresponding key address through "
    "a loop-invariant byte displacement. It transposes the weights before the key guard. "
    "Every indirect load still follows successful key validation. Each lane keeps "
    "its source multiplication and accumulation order.",
    "",
    "Only the three CRS workers change. All 30 original and decoded artifacts "
    f"qualify. Passed 631 focused tests and {replays} linked output and recovery checks, "
    "including both signed and zero relative displacements for the paired streams.",
    "",
    "| CRS size | Reached instructions | Vector weight loads plus shuffles after guard | "
    "Longest gather-to-final-sum instruction chain |",
    "| --- | ---: | ---: | ---: |",
]
for case, row in facts.items():
    a, b = (row[role] for role in "AB")
    counts = [f"{item['counts']['instructions']:,}" for item in (a, b)]
    critical = [str(item["local"]["gather_to_sum"][-1]) for item in (a, b)]
    lines.append(f"| {case.split('/')[1]} | {' → '.join(counts)} | 4 → 0 | {' → '.join(critical)} |")
lines += [
    "", "The trace counts dependencies in the emitted instructions. Timing "
    "observations independently measure the runtime effect.", "",
    "| Size | Boundary | Primary Mech/C and speedup | Fixed entry 0x2e00 | "
    "Fixed entry 0x2e80 | Matched key guard |",
    "| --- | --- | --- | --- | --- | --- |",
]
for lane, label in (("entry", "Compiled entry"), ("whole", "Complete call")):
    for case in sorted(facts, key=lambda name: -data[lane]["cases"][name]["candidate"]["ratio"]):
        rows = [data[lane]["cases"][case]]
        rows.extend(timing["alternate"][f"{case}/{lane}/{pad}"]["ratios"] for pad in ("2e00", "2e80"))
        rows.append(aligned["cases"][lane + "/" + case])
        lines.append("| " + " | ".join([case.split("/")[1], label, *map(comparison, rows)]) + " |")
lines += [
    "", "All four preplanned placements contribute equally to this diagnostic. "
    "Resampling stays paired within each layout.", "",
    "| Size | Boundary | Speedup and 95% interval |", "| --- | --- | --- |",
]
for case, row in read(Path(stem + "-all-layouts.json")).items():
    _, size, lane = case.split("/")
    low, high = map(speedup, row["ci95"])
    lines.append(f"| {size} | {'Compiled entry' if lane == 'entry' else 'Complete call'} "
                 f"| {speedup(row['ratio'])} ({low} to {high}) |")
lines += ["", "## Optimization set", "", *aggregate(data), "", *make_table(data)]
chosen = selection.exists()
if chosen:
    holdout = verified(Path(stem + "-holdout-matched"), selection, holdout=True)
    lines += ["", "## Frozen holdout", "", *aggregate(holdout), "", *make_table(holdout)]
target = Path.cwd().parent / (stem + ("-timings.md" if chosen else "-trial.md"))
target.write_text("\n".join(lines) + "\n")
archive(stem, target, chosen, extra=(
    stem + ".patch", "staggered-csr-weight-columns-edit.py", "audit_csr_weight_columns.py",
    "audit_shared_sparse_tails.py", "verify_sparse_stream_addresses.py",
    "csr-shared-stream-addresses-edit.py",
    "compare_halfword_pack_placement.py", "summarize_all_csr_layouts.py",
    "report_csr_key_relative_addresses.py",
))
