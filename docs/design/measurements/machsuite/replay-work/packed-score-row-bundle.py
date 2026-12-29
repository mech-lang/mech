"""Archive the audited timing observations and proof of the reached row schedule."""
from argparse import ArgumentParser
from pathlib import Path
import subprocess
import sys
import tarfile

from recover_workers import digest, read
from report_matched_iteration import make_table, speedup, verified
from statistics import geometric_mean

cli = ArgumentParser()
cli.add_argument("--reason", required=True)
reason = cli.parse_args().reason
stem = "packed-score-row"
prior = "costed-square-leaves"
main = Path(stem + "-matched")
selection = Path(stem + "-selection.json")
promoted = selection.is_file()
report = Path.cwd().parent / (stem + ("-timings.md" if promoted else "-trial.md"))
primary = verified(main, selection) if promoted else read(main / "results.json")
subprocess.run([sys.executable, stem + "-verify.py"], check=True)
assert "628 passed; 0 failed;" in Path(stem + "-tests.log").read_text()
direct = read(Path(stem + "-direct/summary.json"))
assert len(direct["cases"]) == 36 and direct["comparisons"] == 41_760
assert sum(map(len, read(Path(stem + "-replay/results.json")).values())) == 102
proof = read(Path(stem + "-proof/attribution.json"))
diagnostic = read(Path(stem + "-diagnostic-audit.json"))
sizes = ("small", "stock", "large")
assert set(proof) == {(f"nw/{s}") for s in sizes} and set(diagnostic) == set(sizes)
for row in proof.values():
    assert row["A"]["linked"] == row["B"]["linked"] and len(row["A"]["linked"]) == 6
    assert row["A"]["loop_instructions"] > row["B"]["loop_instructions"]

if not promoted:
    lines = ["# MachSuite packed integer score rows", "",
             f"Previous compiler {primary['baseline'][:10]} and trial {primary['candidate'][:10]} against strict Clang 23.1.4 C on Apple M3.",
             "", reason, "", "Each of the 30 optimization cases used 48 matched blocks at each boundary. The holdout stayed frozen.",
             "", "| Boundary | Previous Mech/C | Trial Mech/C | Speedup | Upper bound below 1× |",
             "| --- | ---: | ---: | ---: | ---: |"]
    for lane, title in (("whole", "Complete call"), ("entry", "Compiled entry")):
        rows = primary[lane]["cases"].values()
        a, b, sp = (geometric_mean(row[k]["ratio"] for row in rows) for k in ("baseline", "candidate", "speedup"))
        wins = sum(row["candidate"]["ci95"][1] < 1 for row in rows)
        lines.append(f"| {title} | {a:.3f}× | {b:.3f}× | {speedup(sp)} | {wins}/30 |")
    report.write_text("\n".join(lines + ["", "## Optimization cases", "", *make_table(primary), ""]))

info = [
    "## Checked integer row recurrence", "",
    "Each four-cell tile subtracts the lane's accumulated left adjustment from its two independent candidates, "
    "takes an exact prefix maximum including the prior score, then restores the adjustment. "
    "Tie priorities use the same coordinates. Static geometry bounds the transformed integers. "
    "Each group checks the newly reached source scores before writing either array. "
    "Wide seeds and incomplete groups use the previous checked row path.",
    "", "The reached score loops account for the following instructions. The counts exclude row setup, tail entry, traceback and publication.",
    "", "| Size | Packed groups | Scalar tail cells | Previous → new reached instructions | Previous → new stack operands |",
    "| --- | ---: | ---: | ---: | ---: |",
]
for size in sizes:
    a, b = (proof[f"nw/{size}"][role] for role in "AB")
    info.append(f"| {size.title()} | {b['groups']:,} | {b['scalar_cells']:,} | "
                f"{a['loop_instructions']:,} → {b['loop_instructions']:,} | "
                f"{a['loop_stack_operands']:,} → {b['loop_stack_operands']:,} |")
info += ["", "The two matched alternate entry placements are separate checks. All changed workers "
          "matched the corresponding emitted score loop machine words at identical addresses within each pair.",
          "", "| Size | Timing boundary | Primary speedup with 95% interval | Offset 0x2e00 | Offset 0x2e80 |",
          "| --- | --- | ---: | ---: | ---: |"]


def estimate(row):
    value = row["speedup"]
    a, b = map(speedup, value["ci95"])
    return f"{speedup(value['ratio'])} ({a} to {b})"


for size in sizes:
    for lane, name in (("whole", "Complete call"), ("entry", "Compiled entry")):
        rows = [primary[lane]["cases"][f"nw/{size}"]] + [diagnostic[size][lane][k] for k in ("2e00", "2e80")]
        info.append("| " + " | ".join([size.title(), name, *map(estimate, rows)]) + " |")
info += ["", "All 628 focused release tests, 41,760 independent direct checks, 102 linked recovery checks, "
          f"and exact original and decoded output checks for all {'39' if promoted else '30'} cases passed. "
          "Only the three Needleman–Wunsch executables changed. The public compiler change contains the lowering and its integration.",
          "", reason]
old = report.read_text()
if info[0] not in old:
    report.write_text(old.rstrip() + "\n\n" + "\n".join(info) + "\n")

files = {report.name: report}
if promoted:
    intervals = report.with_name(stem + "-intervals.md")
    files[intervals.name] = intervals
names = (
    "verify_packed_score_rows.py", "verify_score_order.py", "verify_coordinate_replay.py",
    "verify_range_replay.py", "attribute_packed_score_row.py", "attribute_window.py",
    "profile_radix_hot_paths.py", "recover_workers.py", "time_recovered_matrix.py",
    "check_sparse_placement.py", "qualify_selected_holdout.py", "time_recovered_holdout.py",
    "report_matched_iteration.py", "report_intervals.py", "link_trial_compiler.py",
    "costed-square-leaves-focused-tests.py", "typed-driver.rs", "fixtures.json",
)
files.update((name, Path(name)) for name in names)
for file in Path.cwd().glob(stem + "*"):
    if file.is_file() and file.suffix in (".py", ".json", ".jsonl", ".log", ".patch", ".rs") and not file.name.endswith("-archive.log"):
        files[file.name] = file
for suffix in ("compiler", "probe-objects", "qualified", "proof", "replay", "direct", "matched",
               "placement-small", "placement-stock", "placement-large", "holdout-matched", "holdout-qualified"):
    for file in Path(stem + "-" + suffix).rglob("*"):
        if not file.is_file() or "compact_runtime" in file.parts:
            continue
        if suffix in ("probe-objects", "qualified", "holdout-qualified") and "nw" not in file.parts and file.name not in ("qualification.json", "results.json"):
            continue
        if file.name == "commit" or file.suffix in (".json", ".jsonl", ".asm", ".mec", ".rs", ".stdout", ".samples", ".o"):
            files[str(file)] = file
for file in Path(prior + "-compiler").iterdir():
    if file.name == "commit" or file.suffix == ".json":
        files[str(file)] = file
archive = report.with_name(stem + ("-evidence.tar.gz" if promoted else "-diagnostic.tar.gz"))
with tarfile.open(archive, "w:gz", compresslevel=4) as output:
    for name, file in sorted(files.items()):
        assert file.is_file() and not Path(name).is_absolute()
        output.add(file, arcname=name, recursive=False)
with tarfile.open(archive) as saved:
    assert len(saved.getmembers()) == len(files)
    for member in saved.getmembers():
        assert member.isfile() and saved.extractfile(member).read() == files[member.name].read_bytes()
print(archive.name, len(files), "verified members", digest(archive))
