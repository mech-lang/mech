"""Preserve the reached CRS instructions and matched optimization evidence."""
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
assert len(read(Path(stem+"-qualified/qualification.json"))) == 30
assert sum(row["cases"] for row in read(Path(stem + "-replay/results.json")).values()) == 1356
assert "631 passed; 0 failed" in Path(stem + "-tests.log").read_text()
where = Path(stem + "-aligned-arithmetic")
aligned = read(where/"results.json")
assert aligned["plan_sha256"] == digest(where/"plan.json")
assert aligned["observation_sha256"] == digest(where/"observations.jsonl")
rows = read(Path(stem + "-layout-stratified.json"))

lines = [
    f"# Checked CSR numerical loop at {data['candidate'][:10]}", "", args.decision, "",
    f"Fresh comparison to {data['baseline'][:10]} on Apple M3 with strict Clang 23.1.4 C.",
    "All 30 fixtures qualified in original and decoded forms. All 631 focused checks and 1,356 "
    "linked replays pass, including allocation counts, failure origin, untouched output on refusal, "
    "and exact visible words. Selection precedes all holdout work.",
    "", "The compiler checks initialized immutable offset and key banks before a numerical loop "
    "that maintains one ordered scalar accumulator per row. The checked fallback keeps the same "
    "private result allocation when a bank-wide proof fails. Each memory access in the fast loop "
    "is covered by the original read loans and the successful explicit bank checks.",
    "", "| CRS size | Reached leaf instructions | Reached branches | Numerical gathers | "
    "Tight scalar dot instructions |",
    "| --- | ---: | ---: | ---: | ---: |",
]
for size in ("small", "stock", "large"):
    info = facts["spmv/" + size]
    a, b = (info["trace"][role] for role in "AB")
    assert a["access"]["vector"] == b["access"]["vector"]
    lines.append(f"| {size} | {a['instructions']:,} → {b['instructions']:,} "
                 f"| {a['branches']:,} → {b['branches']:,} | {b['access']['vector']:,} | "
                 f"{info['arithmetic']['A']['instructions']} → {info['arithmetic']['B']['instructions']} |")
lines.extend(["", "The leaf counts include the scans and row controls.", "",
              "| CRS size | Boundary | Primary Mech/C and speedup | Same entry 0x2e00 | "
              "Same entry 0x2e80 | Same hottest scalar loop start |",
              "| --- | --- | --- | --- | --- | --- |"])
for lane, name in (("entry", "Compiled entry"), ("whole", "Complete call")):
    for size in sorted(("small", "stock", "large"),
                       key=lambda x: -data[lane]["cases"]["spmv/"+x]["candidate"]["ratio"]):
        case = "spmv/" + size
        primary = data[lane]["cases"][case]
        alternate = [timed["alternate"][f"{case}/{lane}/{pad}"]["ratios"] for pad in ("2e00", "2e80")]
        diagnostic = aligned["cases"][lane + "/" + case]
        lines.append("| " + " | ".join([size, name, *map(comparison,[primary,*alternate,diagnostic])]) + " |")
lines.extend(["", "The primary and alternate layouts each contribute equally to the following diagnostic.",
              "Sampling stays paired within each layout.", "",
              "| CRS size | Boundary | Speedup and 95% interval |",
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
    stem + ".patch", "admitted-ragged-stream-edit.py", "keep-ragged-bank-on-admission-miss.py",
    "audit_admitted_ragged_stream.py", "verify_gather_prefix.py", "audit_shared_sparse_tails.py",
    "report_admitted_ragged_stream.py", "compare_halfword_pack_placement.py",
    "summarize_even_column_layouts.py", "admitted-ragged-stream-replay/extra-allocation-attempts.json",
))
