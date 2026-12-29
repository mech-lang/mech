"""Describe the selected packed column epilogue and archive its audit."""
from argparse import Namespace
from pathlib import Path
import json
import sys
import tarfile

from recover_workers import digest, read
from report_matched_iteration import LANES, render, speedup, verified

stem = sys.argv[1]
root = Path(stem + "-proof")
selected = Path(stem + "-selection.json")
main = Path(stem + "-matched")
holdout = Path(stem + "-holdout-matched")
data = verified(main, selected)
held = verified(holdout, selected, holdout=True)
effect = read(Path(stem + "-all-layouts.json"))
source = read(root / "emitted.json")
hot = read(Path(stem + "-hot-update/results.json"))
lane_names = dict(whole="Complete call", entry="Compiled entry")
first = "The compiler adds the bias to an ordered dot in SIMD registers before the final paired store. "
first += "The existing product owns the single output allocation. The unchanged 21-instruction dot loops "
first += "continue to perform separate multiplies and additions in source order. Caller workspace execution "
first += "preserves the checked source allocation order. Only the three Backprop Objects changed."
notes = [
    first,
    "The three inputs omit 5,248, 20,864, and 41,728 intermediate cell stores and the corresponding loads. "
    "The entry grows from 65,048 to 67,376 bytes and its frame from 4,240 to 4,304 bytes. Its new outlined "
    "leaf occupies 456 bytes. The existing 424-byte leaf remains available.",
    "The comparison holds the entry address constant at the primary placement and at both fixed offsets. "
    "The final control holds the busiest unchanged weight-update loop at the same absolute address and "
    "verifies all 23 machine words. Each layout contributes equal weight. Its 95% intervals resample "
    "all 48 paired blocks within each layout.",
    "All 30 optimization cases qualified in original and decoded form. The packed leaf and 630 other "
    "native tests passed, as did the exact allocation-denial comparisons. The qualification, output "
    "digests, and matched schedules are retained with every sample.",
]
render(Namespace(stem=stem, note=notes, earlier=None))
out = Path.cwd().parent / (stem + "-timings.md")
lines = [
    "", "## Backprop across code placements", "",
    "| Size | Boundary | Primary Mech/C | Primary 95% upper bound | Primary speedup | Weight-update loop matched | All four layouts |",
    "| --- | --- | ---: | ---: | ---: | ---: | ---: |",
]
for size in ("small", "stock", "large"):
    case = "backprop/" + size
    for lane in LANES:
        row = data[lane]["cases"][case]
        controlled = hot["cases"][lane + "/" + case]["speedup"]
        all_layouts = effect[case + "/" + lane]
        def band(record):
            lo, hi = map(speedup, record["ci95"])
            return f"{speedup(record['ratio'])} ({lo} to {hi})"
        lines.append(
            f"| {size} | {lane_names[lane]} | {row['baseline']['ratio']:.3f}× → {row['candidate']['ratio']:.3f}× "
            f"| {row['candidate']['ci95'][1]:.3f}× | {speedup(row['speedup']['ratio'])} "
            f"| {band(controlled)} | {band(all_layouts)} |"
        )
for label, dataset in (("Optimization set", data), ("Frozen holdout", held)):
    winners = {}
    for role in ("baseline", "candidate"):
        winners[role] = sum(
            all(dataset[lane]["cases"][case][role]["ci95"][1] < 1 for lane in LANES)
            for case in dataset["whole"]["cases"]
        )
    lines += ["", f"{label} cases below both upper bounds went from {winners['baseline']} to {winners['candidate']}."]
lines += ["", "Holdout workers match byte for byte. Their timing differences measure run-to-run variation.", ""]
with out.open("a") as file:
    file.write("\n".join(lines))
print("\n".join(lines[3:11]))

pieces = [
    selected, Path(stem + "-layout-stratified.json"), Path(stem + "-all-layouts.json"),
    out, Path("..", stem + "-intervals.md"), Path(stem + "-summary.json"),
    Path(stem + "-build.log"), Path(stem + "-tests.log"),
    Path(stem + "-compiler/provenance.json"),
    Path(stem + "-qualified/qualification.json"), Path(stem + "-holdout-qualified/qualification.json"),
    Path(stem + "-probe-objects/results.json"),
    Path(stem + "-boundary-recovery/results.json"), Path(stem + "-publication-recovery/results.json"),
    Path(stem + "-bias-admission/results.json"),
    Path("audit_packed_column_bias.py"), Path("compare_packed_bias_hot_update.py"),
    Path("verify_packed_bias_admission.py"), Path("summarize_packed_bias_layouts.py"),
    Path("report_packed_bias_trial.py"), Path("probe_changed_window_objects.py"),
    Path("check_sparse_placement.py"), Path("time_recovered_matrix.py"),
    Path("time_recovered_holdout.py"), Path("report_intervals.py"), Path("report_matched_iteration.py"),
]
pieces.extend(root.glob("*.json"))
for folder in (main, holdout, Path(stem + "-hot-update"), *(Path(stem + "-placement-" + s) for s in ("small", "stock", "large"))):
    pieces.extend(folder / name for name in ("plan.json", "observations.jsonl", "results.json"))
def archive_name(path):
    return str(path.resolve().relative_to(Path.cwd().parent))

manifest = {archive_name(path): digest(path) for path in pieces}
assert len(manifest) == len(pieces) and all(path.is_file() for path in pieces)
manifest_path = Path(stem + "-archive-manifest.json")
with manifest_path.open("w") as file:
    json.dump(manifest, file, indent=2)
    file.write("\n")
archive = Path("..", stem + "-evidence.tar.gz")
temporary = archive.with_suffix(".tmp")
with tarfile.open(temporary, "x:gz") as tar:
    for path in [*pieces, manifest_path]:
        tar.add(path, arcname=archive_name(path))
with tarfile.open(temporary, "r:gz") as tar:
    from hashlib import sha256
    assert len(tar.getmembers()) == len(manifest) + 1
    for name, expected in manifest.items():
        assert sha256(tar.extractfile(name).read()).hexdigest() == expected
temporary.replace(archive)
print(archive, len(manifest)+1, "verified members", digest(archive), flush=True)
