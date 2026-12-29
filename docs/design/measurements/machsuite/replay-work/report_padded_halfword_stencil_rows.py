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
sizes = ("small",)
primary = Path(stem + "-matched")
selection = Path(stem + "-selection.json")
selected = selection.is_file()
data = verified(primary, selection) if selected else read(primary / "results.json")
proof = Path(stem + "-proof")
census = read(proof / "emitted.json")
aligned = Path(stem + "-aligned-arithmetic")
measured = read(aligned / "results.json")
layouts = read(Path(stem + "-all-layouts.json"))
assert len(census) == 1 and len(layouts) == 2
assert len(read(proof / "timed.json")["primary"]) == 2
assert len(read(proof / "timed.json")["alternate"]) == 4
tests = Path(stem + "-tests.log")
assert "631 passed; 0 failed;" in tests.read_text()
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 3
replay = Path(stem + "-replay/results.json")
assert sum(read(replay).values()) == 1832
assert len(read(proof / "signed-bounds.json")) == 4
direct = Path(stem + "-direct/results.json")
assert sum(row["checks"] for row in read(direct).values()) == 720

notes = [
    "The range-proved halfword lowering uses a single eight-lane group for a "
    "short interior row. The packed bank includes initialized padding. Only "
    "the proved interior cells are stored. The private result-buffer offset "
    "is checked for the slower advance of the padded halfword bank.",
    "Small Stencil 3D uses 39 reached instructions per interior row, down from "
    "59. The full trace runs 11,211 instructions, down from 15,487. Issued "
    "packed reads move from 32,928 to 21,952 bytes and packed writes from "
    "8,120 to 4,064 bytes. Input scans read the same source span. Every result "
    "is stored once and each packed read precedes any overlapping result store.",
    "Outside the halfword admission bound the original word path runs after "
    "one extra scan. At plus or minus 5,462 that path reaches 18,497 "
    "instructions versus 15,487 before. Both routes preserve the original "
    "heap reservation and exact output.",
    "All 30 original and decoded benchmarks matched strict Clang C. The 634 "
    "native tests, 720 independent native shape checks and 1,832 linked recovery "
    "comparisons passed. The synthetic shapes cover four through seven "
    "interior cells and both sides of the signed sum bound.",
    args.decision,
]
report = Path("..", stem + ("-timings.md" if selected else "-trial.md"))
if selected:
    render(Namespace(stem=stem, note=notes, earlier=None))
else:
    lines = [
        "# Padded halfword stencil rows", "",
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
diagnostics = [
    ("Repeated leaf on shared buffers", Path(stem + "-leaf-stages"), "observations.txt"),
    ("One leaf call after the cache walk", Path(stem + "-evicted-leaf-stages"), "observations.txt"),
    ("Instrumented compiled entry", Path(stem + "-entry-stages"), "observations.jsonl"),
]
lines += [
    "## Numerical leaf and entry diagnostics", "",
    "The first two diagnostics use the same input and output addresses for both "
    "leaves in one process. They match the within-page arithmetic or admission "
    "loop address. The full leaves are byte-identical to the measured Objects. "
    "The admission variants return immediately after the exact checked packing "
    "and verify the resulting private banks byte for byte. The last diagnostic "
    "times the original numerical leaf within the linked entry, using a "
    "relocated call wrapper. Its leaf is 256 bytes later than the original "
    "link at both entry offsets. All instrumented input and output addresses "
    "are page-aligned. These are diagnostic speedups relative to the published "
    "Mech compiler for A/B and relative to the identical path for A/A.", "",
    "| Diagnostic | Component | Placement | Pair | Speedup (95% interval) |",
    "| --- | --- | ---: | --- | ---: |",
]
for label, folder, log_name in diagnostics:
    d = read(folder / "results.json")
    plan = read(folder / "plan.json")
    assert d["plan_sha256"] == digest(folder / "plan.json")
    assert d.get("observation_sha256", d.get("observations_sha256")) == digest(folder / log_name)
    if "ratios" in d:
        assert len(plan["schedule"]) == 384 and len(d["ratios"]) == 8
        for key, row in d["ratios"].items():
            component, location, pair = key.split("/")
            lines.append(f"| {label} | {component} | 0x{location} | {pair} | {band(row)} |")
    else:
        assert len(plan["schedule"]) == 48 and len(d["cases"]) == 4
        for key, components in d["cases"].items():
            location, pair = key.split("/")
            for component, row in components.items():
                lines.append(f"| {label} | {component} | 0x{location} | {pair} | {band(row)} |")
lines += [
    "", "The warmed same-buffer numerical result improves at both matched "
    "positions. The improvement survives the cache walk alone. Inside the "
    "instrumented entry, the benefit depends on natural leaf placement and "
    "every outside-leaf speedup interval includes zero. The four preplanned "
    "unmodified-entry layouts establish a compiled-entry loss. The independent "
    "numerical gain motivates a follow-up with a smaller hot code footprint.", "",
]

with report.open("a") as f:
    f.write("\n".join(lines))

files = [
    report, tests, replay, direct, Path(stem + "-proof-test.log"), Path(stem + "-tests-build.jsonl"),
    Path(stem + "-compiler/provenance.json"), Path(stem + "-compiler/commit"),
    Path(stem + "-probe-objects/results.json"), Path(stem + "-qualified/qualification.json"),
    Path(stem + "-all-layouts.json"),
    Path("report_padded_halfword_stencil_rows.py"), Path("audit_padded_halfword_stencil_rows.py"),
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
files.extend(Path(name) for name in ("diagnose_short_stencil_leaf.py", "diagnose_short_stencil_entry.py"))
for _, folder, observations in diagnostics:
    files.extend(folder / name for name in ("plan.json", "results.json", observations))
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
