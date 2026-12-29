"""Report the matched sparse contribution trial and verify its archived measurements."""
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
assert sum(row["cases"] for row in read(replay).values()) == 750

qualification = Path(stem + "-qualified/qualification.json")
assert len(read(qualification)) == 30
changed = {"spmv/" + size for size in sizes}
assert {case for case, row in read(Path(stem + "-probe-objects/results.json")).items()
        if row["changed"]} == changed
assert set(census) == changed
first = read(proof / "first-contribution.json")
assert set(first) == changed

notes = [
    "The adjacent-row emitter checks the first two keys, gathers their inputs "
    "and computes the first ordered product and sum before checking the next "
    "two keys. The published four-key guard and the earlier split candidate "
    "reach their first additions eight and eleven instructions after the first "
    "branch. This candidate reaches them after five.",
    "Both rows remain private until their ordered tails finish. Each gather "
    "is guarded, and the trace observes the same non-stack reads and stores. "
    "Each full call reaches three more instructions. The 27 other numerical "
    "objects are byte-identical.",
    "All 30 original and decoded optimization cases match strict Clang C. "
    "The 634 native tests and 750 linked comparisons pass. The linked checks "
    "include bad values at each guarded key, allocation denial, retries and "
    "exact result bytes.",
    "At fixed offset 0x2e00, instrumented stock native execution adds "
    "13.8% of the baseline complete-call time (95% +9.1% to +22.4%). "
    "At 0x2e80 the native interval includes zero. Binding and reclamation "
    "intervals include zero at both offsets. The clocks change the link; "
    "the leaf instructions and compared within-page placements are verified.",
    "With the exact leaves sharing the same data and output addresses in one "
    "process, both hot-loop placements confirm a stock warm gain of 3.1–3.4%. "
    "The original split already gains 2.7–3.0% there. The separate stage "
    "measurement locates the repeatable loss inside the linked native entry.",
    args.decision,
]
report = Path("..", stem + ("-timings.md" if selected else "-trial.md"))
if selected:
    render(Namespace(stem=stem, note=notes, earlier=None))
else:
    lines = [
        "# Early checked SpMV CRS contributions", "",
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

lines += ["", "### Ratios across four matched placements", "",
          "| Size | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |",
          "| --- | --- | ---: | ---: | ---: |"]
for size in sizes:
    case = "spmv/" + size
    fixed = read(Path(stem + "-placement-spmv-" + size + "/results.json"))
    for lane in LANES:
        v = (data[lane]["cases"][case], *fixed[lane]["placement"].values(),
             measured["cases"][lane + "/" + case])
        before, after = (geomean(row[role]["ratio"] for row in v) for role in ("baseline", "candidate"))
        result = layouts[case + "/" + lane]
        assert abs(before / after - result["ratio"]) < 1e-9
        lines.append(f"| {size} | {labels[lane]} | {before:.3f}× | {after:.3f}× | {band(result)} |")

lines.extend(("", "## Reached numerical instructions", "",
              "| Size | Previous → new | Added |", "| --- | ---: | ---: |"))
for case, row in census.items():
    a, b = (row["counts"][role]["instructions"] for role in "AB")
    lines.append(f"| {case.split('/')[1]} | {a:,} → {b:,} | {b-a:,} |")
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
    Path(__file__), Path("audit_interleaved_gather_guards.py"),
    Path("verify_interleaved_gather_guards.py"), Path("verify_sparse_stream_addresses.py"),
    Path("audit_shared_sparse_tails.py"),
    Path("align_rebased_stencil_arithmetic.py"),
    Path("align_macho_text.py"), Path("summarize_narrow_stencil_layouts.py"),
    Path("audit_deinterleaved_halfword_packs.py"), Path("time_recovered_matrix.py"),
    Path("check_sparse_placement.py"), Path("report_matched_iteration.py"),
    Path("finalize_stencil_alignment.py"),
    Path("verify_early_sparse_contribution.py"), Path(stem + "-arithmetic.log"),
    Path("compare_csr_complete_stages.py"), Path("compare_early_sparse_in_one_process.py"),
    *(Path(stem + "-complete-stages-stock") / name for name in
      ("plan.json", "results.json", "observations.jsonl")),
    *(Path(stem + "-shared-buffers") / name for name in
      ("plan.json", "results.json", "observations.txt")),
    Path(stem + "-stages-stock.log"),
    *proof.glob("*.json"), *proof.glob("*.asm"), *proof.glob("*.patch"),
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
