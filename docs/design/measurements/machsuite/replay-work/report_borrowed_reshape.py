"""Report the selected reshape and preserve every matched observation."""
from argparse import Namespace
from hashlib import sha256
from pathlib import Path
import json
import sys
import tarfile

from recover_workers import digest, read
from report_matched_iteration import LANES, render, speedup, verified

stem = sys.argv[1]
selection = Path(stem + "-selection.json")
primary = Path(stem + "-matched")
holdout = Path(stem + "-holdout-matched")
proof = Path(stem + "-proof")
a = verified(primary, selection)
b = verified(holdout, selection, holdout=True)
layouts = read(Path(stem + "-all-layouts.json"))
aligned = read(Path(stem + "-hot-update/results.json"))
notes = [
    "The three Backprop workers borrow the exact existing 192-cell buffer as a rectangular view. "
    "The compiler proves the one-based quotient and remainder of every checked row-major offset. "
    "The only consumer is the following matrix product. The original allocation and copy path "
    "preserves bounded workspace execution and unsupported current views.",
    "The three sizes avoid 7,872, 31,296, and 62,592 intermediate cell reads and writes. "
    "The logical allocation requests change from 820 to 779, 3,260 to 3,097, and 6,520 to 6,194. "
    "The generated entry shrinks from 67,376 to 65,480 bytes and the frame from 4,304 to 3,936 bytes. "
    "Both existing column leaves and the busiest 23-instruction ordered update loop match byte for byte.",
    "All 30 cases qualify in original and decoded form, and all 632 tests pass. "
    "The bound workspace retains every allocation failure, output word and counter. "
    "The automatic heap agrees on failure status and origin at the remaining corresponding "
    "first-step allocations and returns the same output words after retry.",
    "Each timing boundary uses the primary matched entry and two fixed entry offsets. "
    "An independent fourth placement holds the busiest unchanged update loop at the same address. "
    "The equal-weight diagnostic resamples all 48 paired blocks within each layout.",
]
render(Namespace(stem=stem, note=notes, earlier=None))
report = Path("..", stem + "-timings.md")
labels = {"whole": "Complete call", "entry": "Compiled entry"}
lines = [
    "", "## Backprop across measured placements", "",
    "| Size | Boundary | Primary Mech/C | Upper 95% bound | Primary speedup | Update loop matched | All four placements |",
    "| --- | --- | ---: | ---: | ---: | ---: | ---: |",
]


def band(row):
    lo, hi = map(speedup, row["ci95"])
    return f"{speedup(row['ratio'])} ({lo} to {hi})"


for size in ("small", "stock", "large"):
    case = "backprop/" + size
    for lane in LANES:
        values = a[lane]["cases"][case]
        x, y = (values[role]["ratio"] for role in ("baseline", "candidate"))
        upper = values["candidate"]["ci95"][1]
        lines.append(f"| {size} | {labels[lane]} | {x:.3f}× → {y:.3f}× | {upper:.3f}× "
                     f"| {speedup(values['speedup']['ratio'])} | {band(aligned['cases'][lane+'/'+case]['speedup'])} "
                     f"| {band(layouts[case+'/'+lane])} |")
for name, result in (("Optimization set", a), ("Frozen holdout", b)):
    counts = [sum(all(result[lane]["cases"][case][role]["ci95"][1] < 1 for lane in LANES)
                  for case in result["whole"]["cases"]) for role in ("baseline", "candidate")]
    lines += ["", f"{name} cases below both bounds went from {counts[0]} to {counts[1]}."]
lines += ["", "All nine frozen holdout workers used byte-identical executables.", ""]
with report.open("a") as f:
    f.write("\n".join(lines))
print("\n".join(lines[3:11]))

files = [
    selection, report, Path("..", stem + "-intervals.md"), Path(stem + "-summary.json"),
    Path(stem + "-build.log"), Path(stem + "-tests.log"), Path(stem + "-proof-test.log"),
    Path(stem + "-compiler/provenance.json"), Path(stem + "-probe-objects/results.json"),
    Path(stem + "-qualified/qualification.json"), Path(stem + "-holdout-qualified/qualification.json"),
    Path(stem + "-reusable-allocation-sites/census.json"), Path(stem + "-recovery/results.json"),
    Path(stem + "-all-layouts.json"), Path("report_borrowed_reshape.py"),
    Path("audit_borrowed_reshape.py"), Path("count_reshape_allocations.py"),
    Path("verify_borrowed_reshape_recovery.py"), Path("compare_packed_bias_hot_update.py"),
    Path("time_recovered_matrix.py"), Path("time_recovered_holdout.py"),
    Path("report_intervals.py"), Path("report_matched_iteration.py"),
    Path("summarize_packed_bias_layouts.py"), Path("check_sparse_placement.py"),
]
files.extend(proof.glob("*.json"))
folders = [primary, holdout, Path(stem + "-hot-update")]
folders += [Path(stem + "-placement-" + size) for size in ("small", "stock", "large")]
for folder in folders:
    files.extend(folder / name for name in ("plan.json", "results.json", "observations.jsonl"))


def name(path):
    return str(path.resolve().relative_to(Path.cwd().parent))


hashes = {name(path): digest(path) for path in files}
assert len(hashes) == len(files)
manifest = Path(stem + "-archive-manifest.json")
manifest.write_text(json.dumps(hashes, indent=2) + "\n")
archive = Path("..", stem + "-evidence.tar.gz")
with tarfile.open(archive, "x:gz") as tar:
    for path in [*files, manifest]:
        tar.add(path, arcname=name(path))
with tarfile.open(archive, "r:gz") as tar:
    assert len(tar.getmembers()) == len(hashes) + 1
    for member, expected in hashes.items():
        assert sha256(tar.extractfile(member).read()).hexdigest() == expected
print(archive, len(hashes) + 1, "verified members", digest(archive))
