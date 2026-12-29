"""Report the paired-row packed-load trial and verify the measurement archive."""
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
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 3
replay = Path(stem + "-replay/results.json")
assert sum(read(replay).values()) == 1832
assert all(len(edges) == 4 for edges in read(proof / "signed-bounds.json").values())
direct = Path(stem + "-direct/results.json")
assert sum(row["checks"] for row in read(direct).values()) == 720

assert all(row["counts"]["A"]["packed_read_bytes"] * 6 ==
           row["counts"]["B"]["packed_read_bytes"] * 7 for row in census.values())
notes = [
    "The initial paired-row compiler eliminated the intended loads and "
    "increased address instruction counts. The second row used a distant "
    "tap to anchor its first remaining load. The measured version uses "
    "one packed-address base for both rows.",
    "Within a rectangular slab, two adjacent interior rows share a SIMD "
    "input when the compiler proves that the original input and affine "
    "offset agree. The halfword path carries packed inputs through both "
    "rows before widening. The planar row planner retains its existing admission.",
    "For result-backed packing, the compiler proves the last pair's output "
    "stores stay before every live packed input. If separation cannot be "
    "proved, the existing row path remains available. Odd interior heights "
    "use the ordinary emitter for the last row.",
    "The reached traces remove one seventh of packed input loads at each "
    "Stencil 3D size. The packing footprint and result writes are unchanged. "
    "The word fallback and the narrower arithmetic agree at both signed guard edges.",
    "All 30 original and decoded cases match the strict Clang C reference. "
    "The 634 native tests, 720 independent native shape checks and 1,832 "
    "linked recovery comparisons pass.",
    args.decision,
]

report = Path("..", stem + ("-timings.md" if selected else "-trial.md"))
if selected:
    render(Namespace(stem=stem, note=notes, earlier=None))
else:
    lines = [
        "# Shared packed inputs across paired stencil rows", "",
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
    "", "## Stencil 3D placement controls", "",
    "Each entry uses all 48 paired blocks per placement. The final interval "
    "resamples within each of the four equally weighted placements.",
    "", "| Size | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |",
    "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |",
]
folders = [primary, aligned]
for size in sizes:
    case = "stencil3d/" + size
    alt = Path(stem + "-placement-stencil3d-" + size)
    folders.append(alt)
    fixed = read(alt / "results.json")
    for lane in LANES:
        row = data[lane]["cases"][case]
        a, b = (row[role]["ratio"] for role in ("baseline", "candidate"))
        effects = [row["speedup"], *(fixed[lane]["placement"][off]["speedup"] for off in ("2e00", "2e80")),
                   measured["cases"][lane + "/" + case]["speedup"], layouts[case + "/" + lane]]
        lines.append("| " + " | ".join([size, labels[lane], f"{a:.3f}× → {b:.3f}×", *map(band, effects)]) + " |")

lines += ["", "### Ratios across four matched placements", "",
          "| Size | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |",
          "| --- | --- | ---: | ---: | ---: |"]
for size in sizes:
    case = "stencil3d/" + size
    fixed = read(Path(stem + "-placement-stencil3d-" + size + "/results.json"))
    for lane in LANES:
        v = (data[lane]["cases"][case], *fixed[lane]["placement"].values(),
             measured["cases"][lane + "/" + case])
        before, after = (geomean(row[role]["ratio"] for row in v) for role in ("baseline", "candidate"))
        result = layouts[case + "/" + lane]
        assert abs(before / after - result["ratio"]) < 1e-9
        lines.append(f"| {size} | {labels[lane]} | {before:.3f}× | {after:.3f}× | {band(result)} |")

initial_proof = Path("packed-stencil-row-pairs-proof/emitted.json")
first = read(initial_proof)
lines += ["", "## Machine-code trace", "",
          "| Size | Packed read bytes | Reached instructions, baseline → initial → measured | Numerical routine bytes |",
          "| --- | ---: | ---: | ---: |"]
for size in sizes:
    row = census["stencil3d/" + size]
    earlier = first["stencil3d/" + size]
    assert earlier["objects"]["A"] == row["objects"]["A"]
    a, b = (row["counts"][role] for role in "AB")
    early = earlier["counts"]["B"]
    bytes_read = f"{a['packed_read_bytes']:,} → {b['packed_read_bytes']:,}"
    steps = f"{a['instructions']:,} → {early['instructions']:,} → {b['instructions']:,}"
    av, bv = (len(row["leaf_words"][role]) * 4 for role in "AB")
    lines.append(f"| {size} | {bytes_read} | {steps} | {av:,} → {bv:,} |")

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

diagnostics = (
    ("Original input", Path(stem + "-same-buffers")),
    ("Word fallback", Path(stem + "-word-fallback-same-buffers")),
)
lines += [
    "", "## Numerical routine on shared buffers", "",
    "This diagnostic calls byte-verified generated routines on identical "
    "input, output and packed scratch addresses in the same process. Two "
    "placements match the within-page address of the reached arithmetic "
    "loop. A/A calls the identical published routine twice. Cold samples "
    "use the benchmark's cache walk followed by a single call. Warm samples "
    "repeat the direct call. The word-fallback input changes one grid cell "
    "to 5,462 and verifies the reached wide route and exact result. These "
    "ratios describe only the numerical routine on the diagnostic buffers.", "",
    "| Input | Size | Placement | Pair | Regime | Speedup (95% interval) |",
    "| --- | --- | ---: | --- | --- | ---: |",
]
for label, folder in diagnostics:
    data = read(folder / "results.json")
    assert data["plan_sha256"] == digest(folder / "plan.json")
    assert data["observations_sha256"] == digest(folder / "observations.txt")
    assert len(data["cases"]) == 24
    assert len((folder / "observations.txt").read_text().splitlines()) == 1152
    for key, result in data["cases"].items():
        size, location, pair, regime = key.split("/")
        lines.append(f"| {label} | {size} | 0x{location} | {pair} | {regime} | {band(result)} |")
lines += [
    "", "The small word path gains more than 5.6% in the warmed original-input "
    "test. Its cache-evicted effect is unresolved. The larger halfword paths "
    "lose 4.3% to 4.9% with warm identical buffers. The larger word fallback "
    "does not recover a gain. The linked larger losses therefore survive "
    "removing entry setup and varying the agreed arithmetic placement.", "",
]

with report.open("a") as f:
    f.write("\n".join(lines))

files = [
    report, tests, replay, direct, Path(stem + "-proof-test.log"), Path(stem + "-tests-build.jsonl"),
    Path(stem + "-compiler/provenance.json"), Path(stem + "-compiler/commit"),
    Path(stem + "-build.jsonl"), initial_proof,
    Path("packed-stencil-row-pairs-compiler/provenance.json"),
    Path(stem + "-probe-objects/results.json"), Path(stem + "-qualified/qualification.json"),
    Path(stem + "-all-layouts.json"),
    Path("report_packed_stencil_row_pairs.py"), Path("audit_packed_stencil_row_pairs.py"),
    Path("audit_padded_halfword_stencil_rows.py"),
    Path("audit_narrow_stencil_sums.py"),
    Path("verify_narrow_stencil_replay.py"), Path("verify_padded_halfword_stencil_rows.py"),
    Path("align_rebased_stencil_arithmetic.py"),
    Path("align_macho_text.py"), Path("summarize_narrow_stencil_layouts.py"),
    Path("audit_deinterleaved_halfword_packs.py"), Path("time_recovered_matrix.py"),
    Path("check_sparse_placement.py"), Path("report_matched_iteration.py"),
    Path("finalize_stencil_alignment.py"),
    Path(stem + "-arithmetic.log"),
    *proof.glob("*.json"), *proof.glob("*.asm"),
]
files.append(Path("diagnose_paired_stencil_leaves.py"))
for _, folder in diagnostics:
    files.extend(folder / filename for filename in ("plan.json", "observations.txt", "results.json"))
if selected:
    files.extend([selection, Path("select_packed_stencil_row_pairs.py"),
                  Path(stem + "-holdout-qualified/qualification.json"),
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
