"""Report reuse of adjacent packed rows in signed windows and verify the measurement archive."""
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
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 1 + Path(Path(stem+"-parent").read_text().strip()+"-proof-test.log").read_text().count("1 passed; 0 failed;")
replay = Path(stem + "-replay/results.json")
direct = Path(stem + "-direct/results.json")
assert sum(read(replay).values()) == 1832
assert sum(v["checks"] for v in read(direct).values()) == 1008
cases = ("stencil3d/small", "stencil3d/stock", "stencil3d/large")
assert set(cases) == set(census)
notes = [
    "A weighted sum of two products can preserve its edge input by substituting one and zero in independent broadcast slots on the border only. Literal constants are unchanged. The row body retains ordered arithmetic and uses preselected weights instead of widening and selecting each output edge.",
    "The fallback to the original word-width computation runs before publication on an out-of-range input. All 30 optimization cases passed the strict Clang check from original and decoded programs. The native shape tests cover 1,008 cases, with 1,832 linked status and recovery comparisons.",
    "All changed cases have 48 paired blocks at each boundary in each of four matched placements. Counts below follow instruction replay on the frozen inputs.",
    args.decision,
]

report = Path("..", stem + ("-timings.md" if selected else "-trial.md"))
if selected:
    render(Namespace(stem=stem, note=notes, earlier=None))
else:
    lines = [
        "# Preselect broadcast weights at complete-row borders", "",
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
              "| Case | Reached instructions | Edge-only widenings | Result cells written | Packed bytes read |",
              "| --- | ---: | ---: | ---: | ---: |"))
for case in cases:
    rec=census[case]
    def delta(field):
        a,b=(rec["counts"][r][field] for r in "AB")
        return f"{a:,} → {b:,}"
    lines.append(f"| {case} | {delta('instructions')} | {delta('edge_widens')} | {delta('output_cells_written')} | {delta('packed_read_bytes')} |")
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
    report, tests, replay, direct, Path("prepare_identity_weights.py"), Path("identity-weights-reuse.rs"), Path("edit_identity_weights.py"),
    Path(stem+"-experiment-plan.json"), Path(stem+"-proof-test.log"), Path(stem+"-parent"),
    Path(stem+"-compiler/provenance.json"), Path(stem+"-compiler/commit"),
    Path(stem+"-probe-objects/results.json"), Path(stem+"-qualified/qualification.json"),
    Path(stem+"-all-layouts.json"), Path(stem+"-build.jsonl"), Path(stem+"-tests-build.jsonl"),
    Path(__file__), Path("verify_window_masks.py"), Path("plan_identity_weights.py"), Path("run_identity_weights.py"),
    Path("verify_identity_weights.py"), Path("verify_narrow_stencil_replay.py"),
    Path("audit_identity_weights.py"), Path("verify_masked_window_alignment.py"),
    Path("audit_narrow_stencil_sums.py"), Path("audit_padded_halfword_stencil_rows.py"),
    Path("audit_paired_stencil_edges.py"), Path("audit_deinterleaved_halfword_packs.py"),
    Path("align_rebased_stencil_arithmetic.py"), Path("summarize_masked_window_edges.py"),
    Path("time_recovered_matrix.py"), Path("check_sparse_placement.py"), Path("report_matched_iteration.py"),
    *proof.glob("*.json"), *proof.glob("*.asm"), *proof.glob("*.patch"),
]
if selected:
    files.extend([selection, Path("select_identity_weights.py"),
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

files.extend([Path("identity-weights-kernel.rs"),Path("profile_complete_row_zones.py"),
    Path("profile_current_stencil3d.py"),Path("carried-window-rows-window-profile/zones.json"),
    Path("carried-window-rows-window-profile/results.json"),Path("paired-window-rows-proof/emitted.json")])
crosscheck = Path(stem + "-same-buffers")
control = read(crosscheck / "results.json")
assert control["plan_sha256"] == digest(crosscheck / "plan.json")
assert control["observations_sha256"] == digest(crosscheck / "observations.txt")
assert len(control["cases"]) == 24
assert len((crosscheck/"observations.txt").read_text().splitlines()) == 1152
files.extend([Path("prepare_row_loop_crossover.py"), Path("row_loop_crossover.py"),
              Path(stem+"-crossover.log"), crosscheck/"plan.json", crosscheck/"observations.txt", crosscheck/"results.json"])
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
