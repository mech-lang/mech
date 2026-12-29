"""Archive the eight-cell map trial and its matched observations."""
from argparse import ArgumentParser, Namespace
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_matched_iteration import LANES, make_table, render, speedup
from statistics import geometric_mean


parser = ArgumentParser(description=__doc__)
parser.add_argument("stem")
parser.add_argument("parent")
parser.add_argument("--decision", required=True)
args = parser.parse_args()
stem, parent = args.stem, args.parent
selection = Path(stem + "-selection.json")
picked = selection.exists()
result_dir = Path(stem + "-matched")
primary = read(result_dir / "results.json")
assert primary["plan_sha256"] == digest(result_dir / "plan.json")
assert primary["observation_sha256"] == digest(result_dir / "observations.jsonl")
verify = Path(stem + "-verify.py")
script = verify.read_text()
if not picked:
    script = script.replace("[('matched',30),('holdout-matched',9)]", "[('matched',30)]")
    script = script.replace("result=verified(folder,Path(stem+'-selection.json'),not opt)",
                            "result=read(folder/'results.json')")
exec(compile(script, str(verify), "exec"), {})

proof = read(Path(stem + "-proof/results.json"))
assert len(proof) == 3
for item in proof.values():
    assert item["before"]["instructions"] == 30 and item["after"]["instructions"] == 52
    assert item["before"]["stack_accesses"] == item["after"]["stack_accesses"] == 2
    assert item["before"]["address"] == item["after"]["address"]
    assert len(item["after"]["address"]) == 2
assert "628 passed; 0 failed;" in Path(stem + "-tests.log").read_text()
direct = read(Path(stem + "-direct/results.json"))
assert len(direct) == 40 and sum(row["comparisons"] for row in direct.values()) == 16920
for mode in ("replay", "publication"):
    replay = read(Path(stem + "-" + mode, "results.json"))
    assert len(replay) == 6
    assert all(len(row["automatic_after"] if isinstance(row, dict) else row) == 19
               for row in replay.values())

notes = [
    args.decision,
    "The reached eight-cell Backprop weight-update loop uses 52 instructions, down from 60. "
    "Sharing addresses at offsets zero and 32 cuts address work. One carried-sum stack load "
    "and store replace two of each per eight cells. Each of the eight scalar additions consumes "
    "the same term in the same order, with the same floating-point multiplies and nonfinite "
    "publication checks. The steady loop executes 512 groups per example. Its savings are "
    "4,096 instructions and 1,024 stack accesses per example before row setup and cleanup.",
    "All 628 focused tests, 16,920 numerical comparisons, and 114 probes each for replay "
    "and publication passed. All 30 optimization cases qualified in both original and "
    "decoded form against strict Clang output. Only Backprop's three cases changed.",
]
report = Path.cwd().parent / (stem + ("-timings.md" if picked else "-trial.md"))
if picked:
    render(Namespace(stem=stem, earlier=None, note=notes))
else:
    lines = [
        "# MachSuite eight-cell ordered map trial", "",
        f"Fresh matched comparison of `{primary['baseline'][:10]}` and "
        f"`{primary['candidate'][:10]}` against strict Clang 23.1.4 on Apple M3.", "",
        *[line for note in notes for line in (note, "")],
        "The frozen holdout stayed closed.", "",
        "| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Upper bound below 1× |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    for lane, label in zip(LANES, ("Complete call", "Compiled entry"), strict=True):
        cases = list(primary[lane]["cases"].values())
        old, new, gain = (
            geometric_mean(item[side]["ratio"] for item in cases)
            for side in ("baseline", "candidate", "speedup")
        )
        passes = sum(item["candidate"]["ci95"][1] < 1 for item in cases)
        lines.append(f"| {label} | {old:.3f}× | {new:.3f}× | {speedup(gain)} | {passes}/30 |")
    lines.extend(["", "## Optimization cases", "", *make_table(primary), ""])
    report.write_text("\n".join(lines))

diagnostics = read(Path(stem + "-diagnostic-audit.json"))
assert len(diagnostics) == 6
lines = [
    "## Fixed placement diagnostics", "",
    "Each estimate uses its own fixed schedule of 48 matched blocks. The alternate placements "
    "measure location sensitivity. The primary and alternate observations stay separate.", "",
    "| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |",
    "| --- | --- | ---: | ---: | ---: |",
]
for size in ("small", "stock", "large"):
    for lane, label in zip(LANES, ("Complete call", "Compiled entry"), strict=True):
        cells = [f"{mid:+.1f}% ({lo:+.1f}% to {hi:+.1f}%)" for mid, lo, hi in diagnostics[size+"/"+lane]]
        lines.append("| " + " | ".join([size.title(), label, *cells]) + " |")
matched_loop = read(Path(stem + "-loop-audit.json"))
assert len(matched_loop) == 6
lines.extend([
    "", "## Matched hot-loop address", "",
    "The diagnostic link puts the first instruction of the weight-update loop at the same "
    "address in both executables. The trial link uses a lower Mach-O text alignment "
    "field. Both running instruction sequences were verified byte for byte against "
    "the original compiler outputs. The six ratios use 48 separate matched blocks each.", "",
    "| Size | Boundary | Previous Mech/C | Trial Mech/C | Speedup | 95% speedup interval |",
    "| --- | --- | ---: | ---: | ---: | ---: |",
])
for size in ("small", "stock", "large"):
    for lane, label in zip(LANES, ("Complete call", "Compiled entry"), strict=True):
        row = matched_loop[f"backprop/{size}/{lane}"]
        gain = row["speedup"]
        lo, hi = map(speedup, gain["ci95"])
        lines.append(f"| {size.title()} | {label} | {row['before']['ratio']:.3f}× | "
                     f"{row['after']['ratio']:.3f}× | {speedup(gain['ratio'])} | {lo} to {hi} |")
report.write_text(report.read_text().rstrip() + "\n\n" + "\n".join(lines) + "\n")

files = {report.name: report}
if picked:
    interval_report = report.with_name(stem + "-intervals.md")
    files[interval_report.name] = interval_report
scripts = (
    Path(__file__).name, "prepare_wide_square_map.py", "attribute_wide_square_map.py", "attribute_packed_exponent_maxima.py",
    "profile_frozen_training.py", "inspect_frozen_training.py", "profile_backprop_regression.py",
    "align_macho_text.py", "audit_wide_square_alignment.py", stem + "-loop-alignment.py",
    "attribute_window.py", "inspect_affine_tiles.py", "profile_radix_hot_paths.py", "verify_packed_squares.py",
    "verify_packed_map.py", "verify_packed_group.py", "verify_backprop_publication.py",
    "verify_backprop_square_recovery.py", "recover_workers.py", "recover_compilers.py", "link_trial_compiler.py",
    "time_recovered_matrix.py", "time_recovered_holdout.py", "qualify_selected_holdout.py",
    "check_sparse_placement.py", "inspect_root_placement.py", "audit_fixed_placements.py", "typed-driver.rs",
    "fixtures.json", "report_matched_iteration.py", "report_intervals.py", stem + ".patch",
    stem + "-focused-tests.py", stem + "-verify.py", stem + "-preflight.py",
)
files.update({name: Path(name) for name in scripts})
def add(path):
    files[str(path)] = path


for path in Path.cwd().glob(stem + "-*"):
    if path.is_file() and path.suffix in (".log", ".json", ".jsonl") and not path.name.endswith("-archive.log"):
        add(path.relative_to(Path.cwd()))
for suffix in ("compiler", "qualified", "probe-objects", "matched", "holdout-qualified", "holdout-matched",
               "proof", "placement-small", "placement-stock", "placement-large", "direct", "replay", "publication",
               "loop-placement", "loop-inputs", "strict-profile"):
    for path in Path(stem + "-" + suffix).rglob("*"):
        if not path.is_file() or "compact_runtime" in path.parts:
            continue
        if suffix in ("qualified", "probe-objects", "holdout-qualified") and "backprop" not in path.parts:
            if path.name not in ("qualification.json", "results.json"):
                continue
        if (path.suffix in (".json", ".jsonl", ".o", ".asm", ".mec", ".rs", ".c", ".s")
                or path.name == "commit" or path.match("samples-*.txt") or path.match("clang-*.txt")):
            add(path)
for path in Path(parent + "-compiler").iterdir():
    if path.suffix == ".json" or path.name == "commit":
        add(path)
add(Path(parent + "-proof/results.json"))
for name in ("maps.json", "summary.json", "hot-regions.json"):
    add(Path(parent + "-strict-profile", name))
for size in ("small", "stock", "large"):
    for path in Path("cases", "backprop", size).iterdir():
        if path.suffix in (".mec", ".data", ".c", ".h", ".json"):
            add(path)
archive = report.with_name(stem + "-evidence.tar.gz")
with tarfile.open(archive, "w:gz", compresslevel=4) as output:
    for name, source in sorted(files.items()):
        output.add(source, arcname=name, recursive=False)
with tarfile.open(archive) as output:
    assert len(output.getmembers()) == len(files)
    for member in output.getmembers():
        assert member.isfile() and output.extractfile(member).read() == files[member.name].read_bytes()
print(archive.name, len(files), "verified files", digest(archive), flush=True)
