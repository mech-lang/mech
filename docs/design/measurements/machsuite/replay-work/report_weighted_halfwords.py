"""Report full-width edge selection in integer windows and verify the measurement archive."""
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
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 10
replay = Path(stem + "-replay/results.json")
direct = Path(stem + "-direct/results.json")
assert sum(read(replay).values()) == 1832
assert sum(v["checks"] for v in read(direct).values()) == 2016
cases = ("stencil3d/small", "stencil3d/stock", "stencil3d/large")
assert set(cases) == set(census)
notes = [
    "A compiler-derived sum of absolute coefficient weights bounds each product and final sum for immutable linear windows. The packed input scan checks the tighter magnitude. On success a single eight-cell group computes the whole expression and selects edges before widening for the original output.",
    "The fallback to the original word-width computation runs before publication on an out-of-range input. All 30 optimization cases passed the strict Clang check from original and decoded programs. The native shape tests cover 2,016 cases, with 1,832 linked status and recovery comparisons.",
    "All changed cases have 48 paired blocks at each boundary in each of four matched placements. Counts below follow instruction replay on the frozen inputs.",
    args.decision,
]

report = Path("..", stem + ("-timings.md" if selected else "-trial.md"))
if selected:
    render(Namespace(stem=stem, note=notes, earlier=None))
else:
    lines = [
        "# Checked halfword window results", "",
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
    "", "| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |",
    "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |",
]
folders = [primary, aligned]
for case in cases:
    alt = Path(stem + "-placement-" + case.replace("/", "-"))
    folders.append(alt)
    fixed = read(alt / "results.json")
    for lane in LANES:
        row = data[lane]["cases"][case]
        a, b = (row[role]["ratio"] for role in ("baseline", "candidate"))
        effects = [row["speedup"], *(fixed[lane]["placement"][off]["speedup"] for off in ("2e00", "2e80")),
                   measured["cases"][lane + "/" + case]["speedup"], layouts[case + "/" + lane]]
        lines.append("| " + " | ".join([case, labels[lane], f"{a:.3f}× → {b:.3f}×", *map(band, effects)]) + " |")

lines += ["", "### Ratios across four matched placements", "",
          "| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |",
          "| --- | --- | ---: | ---: | ---: | ---: |"]
for case in cases:
    fixed = read(Path(stem + "-placement-" + case.replace("/", "-") + "/results.json"))
    for lane in LANES:
        v = (data[lane]["cases"][case], *fixed[lane]["placement"].values(),
             measured["cases"][lane + "/" + case])
        before, after = (geomean(row[role]["ratio"] for row in v) for role in ("baseline", "candidate"))
        result = layouts[case + "/" + lane]
        assert abs(before / after - result["ratio"]) < 1e-9
        lines.append(f"| {case} | {labels[lane]} | {before:.3f}× | {after:.3f}× | {band(result)} | {result['mech_c']['candidate']['ci95'][1]:.3f}× |")

assert len(read(proof/"alignment.json"))==6
lines.extend(("", "## Complete rows", "",
              "| Case | Reached instructions | Copied edge lanes | Result cells written | Packed bytes read |",
              "| --- | ---: | ---: | ---: | ---: |"))
for case in cases:
    rec=census[case]
    def delta(field):
        a,b=(rec["counts"][r][field] for r in "AB")
        return f"{a:,} → {b:,}"
    lines.append(f"| {case} | {delta('instructions')} | {rec['edge_lanes']:,} | {delta('output_cells_written')} | {delta('packed_read_bytes')} |")
lines.extend(("", "## Signed lane work", "",
              "A single division before packing establishes the dynamic limit on each call. The ordinary signed scan still validates fixed coefficients. The replay distinguishes these early scalar loads from the beginning of result publication and checks the first and last valid values for both signs. Every observed output cell was compared with the original expression. The row counts include low and high products and accumulations, with each SIMD instruction counted once.", "",
              "| Case | Multiply and multiply-add instructions | Edge blends | Extra scalar divisions |",
              "| --- | ---: | ---: | ---: |"))
for case in cases:
    a,b=[census[case]["counts"][role]["ops"] for role in "AB"]
    def products(x):
        return sum(x.get(op,0) for op in ("smull.4s","smlal.4s","smull2.4s","smlal2.4s","mul.8h","mla.8h"))
    assert products(a)==2*products(b)
    assert b.get("udiv",0)==1 and not a.get("udiv",0)
    assert not census[case]["arithmetic"]["B"]["stack_operands"]
    lines.append(f"| {case} | {products(a):,} → {products(b):,} | {a.get('bsl.16b',0):,} → {b.get('bsl.16b',0):,} | 1 |")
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
    report, tests, replay, direct, Path("prepare_weighted_halfwords.py"), Path("edit_weighted_halfwords.py"), Path("refine_weighted_halfwords.py"), Path("invariant-edges-profile-zones.json"),
    Path(stem+"-experiment-plan.json"), Path(stem+"-proof-test.log"), Path(stem+"-parent"),
    Path(stem+"-compiler/provenance.json"), Path(stem+"-compiler/commit"),
    Path(stem+"-probe-objects/results.json"), Path(stem+"-qualified/qualification.json"),
    Path(stem+"-all-layouts.json"), Path(stem+"-build.jsonl"), Path(stem+"-tests-build.jsonl"),
    Path(__file__), Path("verify_window_masks.py"), Path("plan_weighted_halfwords.py"), Path("run_weighted_halfwords.py"),
    Path("verify_weighted_halfwords.py"), Path("verify_narrow_stencil_replay.py"),
    Path("audit_weighted_halfwords.py"), Path("verify_masked_window_alignment.py"),
    Path("audit_narrow_stencil_sums.py"), Path("audit_padded_halfword_stencil_rows.py"),
    Path("audit_paired_stencil_edges.py"), Path("audit_deinterleaved_halfword_packs.py"),
    Path("align_rebased_stencil_arithmetic.py"), Path("summarize_masked_window_edges.py"),
    Path("time_recovered_matrix.py"), Path("check_sparse_placement.py"), Path("report_matched_iteration.py"),
    *proof.glob("*.json"), *proof.glob("*.asm"), *proof.glob("*.patch"),
]
if selected:
    files.extend([selection, Path("select_weighted_halfwords.py"),
                  Path(stem + "-holdout-qualified/qualification.json"),
                  Path("..", stem + "-intervals.md"), Path("time_recovered_holdout.py"),
                  Path("audit_identical_holdout.py")])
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
pending = archive.with_name(archive.name + ".pending")
with tarfile.open(pending, "x:gz") as tar:
    for path in [*files, manifest]:
        tar.add(path, arcname=archive_name(path))
with tarfile.open(pending, "r:gz") as tar:
    assert len(tar.getmembers()) == len(hashes) + 1
    for member, expected in hashes.items():
        assert sha256(tar.extractfile(member).read()).hexdigest() == expected
pending.replace(archive)
print(archive, len(hashes) + 1, "verified members", digest(archive))
