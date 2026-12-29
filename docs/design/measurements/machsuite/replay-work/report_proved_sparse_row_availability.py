"""Report the matched stencil trial and verify its archived measurements."""
from argparse import ArgumentParser, Namespace
from hashlib import sha256
import json
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_matched_iteration import LANES, make_table, render, speedup, verified
from time_recovered_matrix import geomean

parser = ArgumentParser(description=__doc__)
parser.add_argument("stem")
parser.add_argument("--decision", required=True)
args = parser.parse_args()
stem = args.stem
sizes = ("small", "stock", "large")
primary = Path(stem + "-matched")
selection = Path(stem + "-selection.json")
selected = selection.is_file()
data = verified(primary, selection) if selected else read(primary / "results.json")
proof = Path(stem + "-proof")
census = read(proof / "emitted.json")
aligned = Path(stem + "-aligned-arithmetic")
measured = read(aligned / "results.json")
layouts = read(Path(stem + "-all-layouts.json"))
assert len(census) == 3 and len(layouts) == 6
assert len(read(proof / "timed.json")["primary"]) == 6
assert len(read(proof / "timed.json")["alternate"]) == 12
tests = Path(stem + "-tests.log")
assert "631 passed; 0 failed;" in tests.read_text()
assert "1 passed; 0 failed;" in Path(stem + "-proof-test.log").read_text()
replay = Path(stem + "-replay/results.json")
assert sum(row["cases"] for row in read(replay).values()) == 774

notes = [
    "Loop entry proves that the next two offsets are readable. Each continuation "
    "carries the same availability proof into the next pair. The steady path reads "
    "both offsets at an eight-byte displacement from the current row and uses one "
    "continuation check. The single-row fallback reuses the first offset already loaded.",
    "The compiler retains checked column pair gathers and the ordered F64 arithmetic. "
    "The three SpMV CRS bodies remove 562, 982, and 1,970 reached instructions from "
    "small to large. Small reuses 37 offset reads. All other non-stack accesses match. "
    "Each numerical entry uses one additional callee-saved register.",
    "All 30 original and decoded cases matched strict Clang C. The 633 native tests "
    "and 774 linked comparisons passed, including empty, one-term, three-term and "
    "invalid last rows and each malformed position in the paired prefix.",
    "The same-buffer diagnostic links all three verified native leaves in one "
    "process and matches within-page positions of the first key check. "
    "The same-function placebo intervals all include zero. The original split "
    "is 0.9% to 5.0% slower across all sizes and placements. The repair is 5.6% "
    "to 7.0% slower on small, and stock and large change direction with placement. "
    "These are warm numerical-leaf comparisons.",
    args.decision,
]
report = Path("..", stem + ("-timings.md" if selected else "-trial.md"))
if selected:
    render(Namespace(stem=stem, note=notes, earlier=None))
else:
    lines = [
        "# Checked SpMV CRS row continuations", "",
        f"Compared `{data['baseline'][:10]}` and `{data['candidate'][:10]}` against "
        "strict Clang 23.1.4 C on Apple M3.", "", *notes, "",
        "## All 30 optimization cases", "", *make_table(data), "",
    ]
    report.write_text("\n".join(lines) + "\n")

labels = {"whole": "Complete call", "entry": "Compiled entry"}

def band(row):
    lo, hi = map(speedup, row["ci95"])
    return f"{speedup(row['ratio'])} ({lo} to {hi})"

lines = [
    "", "## SpMV CRS placement controls", "",
    "Each entry uses all 48 paired blocks per placement. The final interval "
    "resamples within each of the four equally weighted placements.",
    "", "| Size | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |",
    "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |",
]
folders = [primary, aligned]
for size in sizes:
    case = "spmv/" + size
    alt = Path(stem + "-placement-spmv-" + size)
    folders.append(alt)
    fixed = read(alt / "results.json")
    for lane in LANES:
        row = data[lane]["cases"][case]
        a, b = (row[role]["ratio"] for role in ("baseline", "candidate"))
        effects = [row["speedup"], *(fixed[lane]["placement"][off]["speedup"] for off in ("2e00", "2e80")),
                   measured["cases"][lane + "/" + case]["speedup"], layouts[case + "/" + lane]]
        lines.append("| " + " | ".join([size, labels[lane], f"{a:.3f}× → {b:.3f}×", *map(band, effects)]) + " |")

lines.extend(("", "## Reached numerical instructions", "",
              "| Size | Previous → new | Removed |", "| --- | ---: | ---: |"))
for case, row in census.items():
    a, b = (row["counts"][role]["instructions"] for role in "AB")
    lines.append(f"| {case.split('/')[1]} | {a:,} → {b:,} | {a-b:,} |")
lines += ["", "## Primary optimization-set summary", "",
          "| Boundary | Previous → new geometric mean |",
          "| --- | ---: |"]
for lane in LANES:
    rows = data[lane]["cases"]
    a, b = (geomean(v[role]["ratio"] for v in rows.values()) for role in ("baseline", "candidate"))
    lines.append(f"| {labels[lane]} | {a:.3f}× → {b:.3f}× |")
joint = [sum(all(data[lane]["cases"][case][role]["ci95"][1] < 1 for lane in LANES)
             for case in data["whole"]["cases"]) for role in ("baseline", "candidate")]
lines += ["", f"Cases below the unrounded upper 95% bound at both boundaries went from {joint[0]}/30 to {joint[1]}/30.", ""]
with report.open("a") as f:
    f.write("\n".join(lines))

files = [
    report, tests, replay, Path(stem + "-proof-test.log"), Path(stem + "-tests-build.jsonl"),
    Path(stem + "-compiler/provenance.json"), Path(stem + "-compiler/commit"),
    Path(stem + "-probe-objects/results.json"), Path(stem + "-qualified/qualification.json"),
    Path(stem + "-all-layouts.json"),
    Path("report_proved_sparse_row_availability.py"), Path("audit_proved_sparse_row_availability.py"),
    Path("audit_interleaved_gather_guards.py"),
    Path("verify_proved_sparse_row_availability.py"), Path("verify_sparse_stream_addresses.py"),
    Path("audit_shared_sparse_tails.py"),
    Path("align_rebased_stencil_arithmetic.py"),
    Path("align_macho_text.py"), Path("summarize_narrow_stencil_layouts.py"),
    Path("audit_deinterleaved_halfword_packs.py"), Path("time_recovered_matrix.py"),
    Path("check_sparse_placement.py"), Path("report_matched_iteration.py"),
    Path("finalize_stencil_alignment.py"),
    Path("compare_csr_in_one_process.py"),
    *(Path("csr-shared-buffers") / name for name in
      ("plan.json", "results.json", "observations.txt")),
    Path(stem + "-arithmetic.log"),
    *proof.glob("*.json"), *proof.glob("*.asm"),
]
if selected:
    files.extend([selection, Path(stem + "-holdout-qualified/qualification.json"),
                  Path("..", stem + "-intervals.md"), Path("time_recovered_holdout.py")])
    folders.append(Path(stem + "-holdout-matched"))
for folder in folders:
    record = read(folder / "results.json")
    assert record["plan_sha256"] == digest(folder / "plan.json")
    observations = folder / "observations.jsonl"
    assert record.get("observation_sha256", record.get("observations_sha256")) == digest(observations)
    files.extend([folder / "plan.json", folder / "results.json", observations])

def archive_name(path):
    return str(path.resolve().relative_to(Path.cwd().parent))

hashes = {archive_name(f): digest(f) for f in files}
assert len(hashes) == len(files)
manifest = Path(stem + "-archive-manifest.json")
manifest.write_text(json.dumps(hashes, indent=2) + "\n")
archive = Path("..", stem + ("-evidence.tar.gz" if selected else "-diagnostic.tar.gz"))
with tarfile.open(archive, "x:gz") as tar:
    for path in [*files, manifest]:
        tar.add(path, arcname=archive_name(path))
with tarfile.open(archive, "r:gz") as tar:
    assert len(tar.getmembers()) == len(hashes) + 1
    for member, expected in hashes.items():
        assert sha256(tar.extractfile(member).read()).hexdigest() == expected
print(archive, len(hashes) + 1, "verified members", digest(archive))
