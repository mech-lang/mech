"""Report independent complete ranges and verify the measurement archive."""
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
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 6 + int(Path(stem+"-parent").read_text().strip().startswith("masked-window-edges"))
replay = Path(stem + "-replay/results.json")
direct = Path(stem + "-direct/results.json")
assert sum(len(row) for row in read(replay).values()) == 48
assert sum(read(direct).values()) == 21_120
cases = ("merge/small", "merge/stock", "merge/large")
assert set(cases) == set(census)
notes = [
    "Where four disjoint ranges fit, four independent cursor choices share the same progress update and loop branch. Each range retains the original order and tie treatment. The compiler still writes the complete mirrored scratch and resumes ordinary execution at the first incomplete range.",
    "All 120 combinations of optimization case, boundary and input form match the published compiler's output digest and storage trace. The four placements match the primary entry, two fixed entries and the first load in the main selection loop. Each layout receives equal weight.",
    f"The {631+Path(stem+'-proof-test.log').read_text().count('1 passed; 0 failed;')} focused tests, 21,120 independent span checks, 48 linked "
    "recovery checks, and all 30 original and decoded reference-output "
    "qualifications passed.",
    args.decision,
]

report = Path("..", stem + ("-timings.md" if selected else "-trial.md"))
if selected:
    render(Namespace(stem=stem, note=notes, earlier=None))
else:
    lines = [
        "# Grouping independent selections across complete disjoint ranges", "",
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
    "", "## Merge Sort placement controls", "",
    "Each entry uses all 48 paired blocks per placement. The final interval "
    "resamples within each of the four equally weighted placements.",
    "", "| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Paired loop matched | All four placements |",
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

assert len(read(proof/"alignment.json"))==6
lines.extend(("", "## Multi-range selection loop", "",
              "The table counts the instructions and progress branches of the reached wide selection iterations. Mirror copies, admission, tail ranges, and both shorter passes are outside these counts. Every selected output still reads its two ends and stores one word.", "",
              "| Case | Affected cells | Branches before → after | Loop instructions before → after |",
              "| --- | ---: | ---: | ---: |"))
for case in cases:
    t=census[case]["traffic"]
    lines.append(f"| {case} | {t['cells']:,} | {t['old_backedges']:,} → {t['new_backedges']:,} | {t['old_loop_instructions']:,} → {t['new_loop_instructions']:,} |")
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
    report, tests, replay, direct, Path("prepare_four_complete_ranges.py"), Path("plan_four_complete_ranges.py"), Path(stem+"-parent"), Path("profile_merge_call_parts.py"), Path("register-spans-merge-call-parts/profile.json"), Path("edit_four_complete_ranges.py"),
    Path(stem + "-experiment-plan.json"),  Path(stem + "-proof-test.log"), Path(stem + "-tests-build.jsonl"),
    Path(stem + "-compiler/provenance.json"), Path(stem + "-compiler/commit"),
    Path(stem + "-build.jsonl"),
    Path(stem + "-probe-objects/results.json"), Path(stem + "-qualified/qualification.json"),
    Path(stem + "-all-layouts.json"),
    Path(__file__), Path("audit_typed_fold_literals.py"), Path("audit_four_complete_ranges.py"),
    Path("verify_merge_read_recovery.py"), Path("verify_four_complete_ranges.py"),
    Path("align_typed_fold_arithmetic.py"),
    Path("align_macho_text.py"), Path("summarize_all_merge_layouts.py"),
    Path("audit_shared_right_lane_products.py"), Path("time_recovered_matrix.py"),
    Path("check_sparse_placement.py"), Path("report_matched_iteration.py"),
    Path("verify_four_range_alignment.py"), Path("run_four_complete_ranges.py"),
    Path("register-spans-merge-profile/four-range-census.json"),
    Path("register-spans-merge-profile/timed-word-audit.json"),
    Path("register-spans-merge-profile/results.json"),
    Path("measure_four_complete_ranges.py"), Path("profile_merge_hot_paths.py"), Path("audit_merge_timed_words.py"),
    Path(stem + "-arithmetic.log"),
    *proof.glob("*.json"), *proof.glob("*.asm"), *proof.glob("*.patch"),
]
if selected:
    files.extend([selection, Path("select_four_complete_ranges.py"),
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
