"""Report SIMD continuation masks for sparse fixed-width folds and verify the timing archive."""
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
assert len(census) == 2 and len(layouts) == 4
assert len(read(proof / "timed.json")["primary"]) == 4
assert len(read(proof / "timed.json")["alternates"]) == 8
tests = Path(stem + "-tests.log")
assert "631 passed; 0 failed;" in tests.read_text()
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 4
replay = Path(stem + "-replay/results.json")
direct = Path(stem + "-direct/results.json")
assert sum(q["cases"] for q in read(replay).values()) == 1428
assert sum(q["cases"] for q in read(direct).values()) == 58624
cases = ("ellpack/small", "ellpack/stock")
assert set(cases) == set(census)
assert len(read(proof/"alignment.json"))==4
assert read(Path(stem+"-experiment-plan.json"))["proof"] == digest(proof/"emitted.json")
notes = [
    "Each pair computes an ordered prefix. A 64-bit mask records which rows still need "
    "their checked suffix. Only the private output stores intermediate values. "
    "The streamed schedule for larger working sets is unchanged.",
    "All 30 original and decoded optimization programs match strict Clang C. "
    "The 635 focused tests, 58,624 raw comparisons and 1,428 linked checks pass. "
    "The experiment includes 2,880 primary, 384 fixed-entry and 192 matched-load triplets.",
    args.decision,
]

report = Path("..", stem + ("-timings.md" if selected else "-trial.md"))
if selected:
    render(Namespace(stem=stem, note=notes, earlier=None))
else:
    lines = [
        "# Sparse-row continuations in SIMD masks", "",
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
    "", "## ELLPACK placement controls", "",
    "Each entry uses all 48 paired blocks per placement. The final interval "
    "resamples within each of the four equally weighted placements.",
    "", "| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First indirect load matched | All four placements |",
    "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |",
]
folders = [primary, aligned]
for case in cases:
    alt = Path(stem + "-placement-" + case.split("/")[-1])
    folders.append(alt)
    fixed = read(alt / "results.json")
    for lane in LANES:
        row = data[lane]["cases"][case]
        a, b = (row[role]["ratio"] for role in ("baseline", "candidate"))
        effects = [row["speedup"], *(fixed[lane]["placement"][off]["speedup"] for off in ("2e00", "2e80")),
                   measured["cases"][lane + "/" + case]["speedup"], layouts[case + "/" + lane]]
        lines.append("| " + " | ".join([case, labels[lane], f"{a:.3f}× → {b:.3f}×", *map(band, effects)]) + " |")

lines += ["", "### Ratios across four matched placements", "",
          "| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |",
          "| --- | --- | ---: | ---: | ---: |"]
for case in cases:
    fixed = read(Path(stem + "-placement-" + case.split("/")[-1] + "/results.json"))
    for lane in LANES:
        v = (data[lane]["cases"][case], *fixed[lane]["placement"].values(),
             measured["cases"][lane + "/" + case])
        before, after = (geomean(row[role]["ratio"] for row in v) for role in ("baseline", "candidate"))
        result = layouts[case + "/" + lane]
        assert abs(before / after - result["ratio"]) < 1e-9
        lines.append(f"| {case} | {labels[lane]} | {before:.3f}× | {after:.3f}× | {band(result)} |")

lines.extend(("", "## Reached work on the frozen inputs", "",
              "The numerical instruction trace checks raw outputs and replays memory addresses. "
              "The indexed reads exclude the initial scalar read used for signed-zero classification. "
              "The partial output updates incur one extra read and store each.", "",
              "| Case | Branches | SIMD to integer moves | Indexed reads | Partial output updates | Leaf instructions executed |",
              "| --- | ---: | ---: | ---: | ---: | ---: |"))
for case in cases:
    row = census[case]
    a, b = [row[r]["counts"] for r in "AB"]
    lines.append(f"| {case} | {a['branches']:,} → {b['branches']:,} | "
                 f"{a['ops']['mov.d']} → {b['ops']['mov.d']} | "
                 f"{a['access']['vector']-1:,} → {b['access']['vector']-1:,} | "
                 f"0 → {row['deferred']} | {a['instructions']:,} → {b['instructions']:,} |")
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
    report, tests, replay, direct, Path("run_block_sparse_continuations.py"),
    Path(stem + "-experiment-plan.json"),  Path(stem + "-proof-test.log"), Path(stem + "-tests-build.jsonl"),
    Path(stem + "-compiler/provenance.json"), Path(stem + "-compiler/commit"),
    Path(stem + "-build.jsonl"),
    Path(stem + "-probe-objects/results.json"), Path(stem + "-qualified/qualification.json"),
    Path(stem + "-all-layouts.json"),
    Path(__file__), Path("audit_deinterleaved_halfword_packs.py"), Path("audit_block_sparse_continuations.py"),
    Path("verify_carried_prefix_recovery.py"), Path("verify_block_sparse_continuations.py"),
    Path("streamed-padding-keys-direct.py"), Path("verify_gather_prefix.py"), Path("audit_shared_sparse_tails.py"),
    Path("align_rebased_stencil_arithmetic.py"),
    Path("align_macho_text.py"), Path("summarize_all_block_sparse_layouts.py"),
    Path("audit_shared_right_lane_products.py"), Path("time_recovered_matrix.py"),
    Path("check_sparse_placement.py"), Path("report_matched_iteration.py"),
    Path("verify_block_sparse_alignment.py"),
    Path(stem + "-arithmetic.log"),
    Path("complete-span-progress-ellpack-profile/results.json"), Path("profile_published_ellpack.py"),
    *proof.glob("*.json"), *proof.glob("*.asm"), *proof.glob("*.patch"),
]
if selected:
    files.extend([selection, Path("select_block_sparse_continuations.py"),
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
