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
stem = "bulk-zero-affine-fill"
prior = "vector-score-broadcast"
main = Path(stem + "-matched")
selection = Path(stem + "-selection.json")
promoted = selection.is_file()
report = Path.cwd().parent / (stem + ("-timings.md" if promoted else "-trial.md"))
primary = verified(main, selection) if promoted else read(main / "results.json")
subprocess.run([sys.executable, stem + "-verify.py"], check=True)
assert "628 passed; 0 failed;" in Path(stem + "-tests.log").read_text()
direct = read(Path(stem + "-direct/results.json"))
assert len(direct) == 30 and sum(d["bulk"] for d in direct.values()) == 10
assert sum(d["exact_calls"] for d in direct.values()) == 90
assert sum(map(len, read(Path(stem + "-replay/results.json")).values())) == 102
proof = read(Path(stem + "-proof/attribution.json"))
diagnostic = read(Path(stem + "-diagnostic-audit.json"))
sizes = ("small", "stock", "large")
assert set(proof) == {(f"nw/{s}") for s in sizes} and set(diagnostic) == set(sizes)
for row in proof.values():
    a, b = row.values()
    assert len(a["timed"]) == len(b["timed"]) == 6
    assert a["initializer_words"] > b["initializer_words"]
    assert a["cells"] == b["cells"] and not a["external_clear"] and b["external_clear"]

if not promoted:
    lines = ["# MachSuite bulk clears for sparse affine fills", "",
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
    "## Sparse affine initializer", "",
    "Clear the same privately allocated buffer in one bulk operation. Then emit only the proved nonzero pieces. "
    "The original source-order allocation path, output body and ownership are preserved.",
    "", "The output size stays fixed. The interior rows no longer execute per-cell zero stores in the emitted initializer.",
    "", "| Size | Interior cells | Bulk clear bytes | Overlay cells | Initializer words |",
    "| --- | ---: | ---: | ---: | ---: |",
]
for size in sizes:
    a, b = (proof[f"nw/{size}"][role] for role in "AB")
    info.append(f"| {size.title()} | {b['interior']:,} | {b['cells']*8:,} | {b['sparse_cells']:,} | "
                f"{a['initializer_words']:,} → {b['initializer_words']:,} |")
info += ["", "The two matched alternate entry placements are separate checks. All changed workers "
          "matched the corresponding nonrelocated native body and initializer words at identical addresses within each pair.",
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
info += ["", "All 628 focused release tests, 90 exact direct calls across 30 forms, 102 linked recovery checks, "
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
    "verify_bulk_zero_affine_fill.py", "verify_affine_grid.py", "verify_score_row_runs.py", "verify_coordinate_replay.py",
    "verify_range_replay.py", "attribute_bulk_zero_affine_fill.py", "attribute_window.py",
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
               "placement-small", "placement-stock", "placement-large", "holdout-matched", "holdout-qualified", "exact-profile"):
    for file in Path(stem + "-" + suffix).rglob("*"):
        if not file.is_file() or "compact_runtime" in file.parts:
            continue
        if suffix in ("probe-objects", "qualified", "holdout-qualified") and "nw" not in file.parts and file.name not in ("qualification.json", "results.json"):
            continue
        if file.name == "commit" or file.match("samples-*.txt") or file.suffix in (".json", ".jsonl", ".asm", ".mec", ".rs", ".stdout", ".samples", ".o"):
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
