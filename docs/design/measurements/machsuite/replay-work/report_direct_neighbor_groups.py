"""Report two ordered members per guard and verify the measurement archive."""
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
assert len(census) == 1 and len(layouts) == 2
assert len(read(proof / "timed.json")["primary"]) == 2
assert len(read(proof / "timed.json")["alternate"]) == 4
tests = Path(stem + "-tests.log")
assert "631 passed; 0 failed;" in tests.read_text()
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 6
replay = Path(stem + "-replay/results.json")
direct = Path(stem + "-memo-direct/results.json")
assert sum(read(replay).values()) == 162
assert sum(row["after"]["cases"] for row in read(direct).values()) == 64
cases = ("md-grid/small",)
assert set(cases) == set(census)
notes = [
    "The direct schedule retains the earlier small object. The stock and large programs have a separate packed traversal, so their original native code is restored byte for byte. The fresh timing below includes all four planned placements.",
    "Two neighboring elements from each admitted stream enter one SIMD register. A single horizontal test covers the two contributions for both independent origins. Every lane must admit the original arithmetic branch. Otherwise the original loop resumes with the initial cursor and sums.",
    "The source order of multiplications, division and accumulation is unchanged. The fixed-entry placements and the matched first vector division complement the primary entry. Each layout has equal weight.",
    "All 30 cases in original and decoded forms matched the Clang output. The 637 focused tests, 162 linked recovery checks and 64 independent memo checks passed.",
    args.decision,
]

report = Path("..", stem + ("-timings.md" if selected else "-trial.md"))
if selected:
    render(Namespace(stem=stem, note=notes, earlier=None))
else:
    lines = [
        "# Grouping ordered neighbor loads and guard checks", "",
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
    "", "## MD Grid placement controls", "",
    "Each entry uses all 48 paired blocks per placement. The final interval "
    "resamples within each of the four equally weighted placements.",
    "", "| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |",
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
          "| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |",
          "| --- | --- | ---: | ---: | ---: |"]
for case in cases:
    fixed = read(Path(stem + "-placement-" + case.replace("/", "-") + "/results.json"))
    for lane in LANES:
        v = (data[lane]["cases"][case], *fixed[lane]["placement"].values(),
             measured["cases"][lane + "/" + case])
        before, after = (geomean(row[role]["ratio"] for row in v) for role in ("baseline", "candidate"))
        result = layouts[case + "/" + lane]
        assert abs(before / after - result["ratio"]) < 1e-9
        lines.append(f"| {case} | {labels[lane]} | {before:.3f}× | {after:.3f}× | {band(result)} |")

assert len(read(proof / "alignment.json"))==2
lines.extend(("", "## Reached paired-origin work", "",
              "The first column counts the two-member arithmetic path in the linked code. Dynamic counts use the frozen fixture schedule, including probes that decline and replay. The transferred predicates here are the horizontal decisions for paired origins. Wide loads reduce the number of load instructions. Declined probes increase total bytes read.", "",
              "| Case | Instructions for two admitted members | SIMD transfers | Coordinate loads | Additional bytes from declined probes |",
              "| --- | ---: | ---: | ---: | ---: |"))
for case in cases:
    row=census[case]
    t=row["schedule"]
    before=2*sum(row["A"]["single"].values())
    after=sum(row["B"]["double"].values())
    lines.append(f"| {case} | {before} → {after} | {t['old_transfers']:,} → {t['new_transfers']:,} | {t['old_loads']:,} → {t['new_loads']:,} | {t['extra_read_bytes']:,} |")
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
    report, tests, replay, direct, Path("edit_grouped_neighbor_loads.py"), Path("edit_direct_neighbor_groups.py"), Path("combined_direct_workers.py"), Path("verify_recovered_direct_group.py"),
    Path(stem + "-experiment-plan.json"), Path(stem + "-direct.log"), Path(stem + "-proof-test.log"), Path(stem + "-tests-build.jsonl"),
    Path(stem + "-compiler/provenance.json"), Path(stem + "-compiler/commit"),
    Path(stem + "-build.jsonl"),
    Path(stem + "-probe-objects/results.json"), Path(stem + "-qualified/qualification.json"),
    Path(stem + "-all-layouts.json"),
    Path(__file__), Path("audit_typed_fold_literals.py"), Path("audit_direct_neighbor_groups.py"),
    Path("verify_md_grid_recovery.py"), Path("verify_paired_origin_memo.py"),
    Path("align_typed_fold_arithmetic.py"),
    Path("align_macho_text.py"), Path("summarize_direct_neighbor_groups.py"),
    Path("audit_shared_right_lane_products.py"), Path("time_recovered_matrix.py"),
    Path("check_sparse_placement.py"), Path("report_matched_iteration.py"),
    Path("run_direct_neighbor_groups.py"), Path("verify_neighbor_guard_alignment.py"),
    Path("edit_neighbor_guard_groups.py"), Path("count_neighbor_guard_groups.py"),
    Path("profile_md_grid.py"), Path("audit_md_grid_timed_words.py"), Path("profile_neighbor_transfers.py"),
    Path("register-spans-md-grid-profile/results.json"), Path("register-spans-md-grid-profile/timed-word-audit.json"),
    Path("register-spans-md-grid-profile/guard-shares.json"), Path("register-spans-neighbor-guard-census.json"),
    Path("plan_direct_neighbor_groups.py"),
    Path(stem + "-arithmetic.log"),
    *proof.glob("*.json"), *proof.glob("*.asm"), *proof.glob("*.patch"),
]
if selected:
    files.extend([selection, Path("select_direct_neighbor_groups.py"),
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
