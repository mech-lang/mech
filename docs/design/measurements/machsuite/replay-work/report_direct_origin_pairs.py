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
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == Path(Path(stem+"-parent").read_text().strip()+"-proof-test.log").read_text().count("1 passed; 0 failed;")
replay = Path(stem + "-replay/results.json")
direct = Path(stem + "-memo-direct/results.json")
assert sum(read(replay).values()) == 162
assert sum(row["after"]["cases"] for row in read(direct).values()) == 512
cases = ("md-grid/small",)
assert set(cases) == set(census)
notes = [
    "A direct schedule cannot avoid packing costs by computing a duplicate middle lane. Recover two disjoint pairs there and keep overlapping tails where a lone origin could require staging a neighborhood. The direct object exactly matches its earlier version. The two packed objects match the immediately preceding compiler byte for byte.",
    "The original and decoded forms matched all 30 strict C references. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.",
    "The first packed check still required different objects on each side. On this repair packed ranges must stay identical. The corrected check requires that equality and still validates every output and status. The direct worker must differ.",
    args.decision,
]

report = Path("..", stem + ("-timings.md" if selected else "-trial.md"))
if selected:
    render(Namespace(stem=stem, note=notes, earlier=None))
else:
    lines = [
        "# Use disjoint origin pairs for directly borrowed ranges", "",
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
lines.extend(("", "## Traversal work", "",
              "Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Each eliminated duplicate lane restores a single-origin walk on direct records. Mixed groups still evaluate the original branch on each lane. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.", "",
              "| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |",
              "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"))
for case in cases:
    row=census[case]
    t=row["schedule"]
    def delta(key):
        return f"{t['before'][key]:,} → {t['after'][key]:,}"
    before,after=(sum(row[role]['double'].values()) for role in 'AB')
    x,y=(len(row[role]['reloads']) for role in 'AB')
    old_bytes,new_bytes=(row[role]["stack_bytes_for_unmixed_groups"] for role in "AB")
    lines.append(f"| {case} | {delta('groups_3')} | {delta('groups_1')} | {delta('member_visits')} | {delta('guard_lanes')} | {before} → {after} | {x} → {y} | {old_bytes:,} → {new_bytes:,} |")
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
    report, tests, replay, direct, Path("prepare_overlapping_memo.py"), Path(Path(stem+"-parent").read_text().strip()+"-proof-test.log"), Path("consecutive-origins-proof/emitted.json"), Path("overlapping-origins-proof/emitted.json"), Path("overlapping-origins-all-layouts.json"), Path("edit_direct_origin_pairs.py"),
    Path(stem + "-experiment-plan.json"), Path(stem + "-direct.log"), Path(stem + "-proof-test.log"), Path(stem + "-tests-build.jsonl"),
    Path(stem + "-compiler/provenance.json"), Path(stem + "-compiler/commit"),
    Path(stem + "-build.jsonl"),
    Path(stem + "-probe-objects/results.json"), Path(stem + "-qualified/qualification.json"),
    Path(stem + "-all-layouts.json"),
    Path(__file__), Path("audit_typed_fold_literals.py"), Path("audit_direct_origin_pairs.py"),
    Path("verify_md_grid_recovery.py"), Path("verify_overlapping_packed.py"), Path("verify_direct_origin_packed.py"), Path("check_direct_origin_memo.py"), Path(stem+"-preserved.log"),
    Path("align_typed_fold_arithmetic.py"),
    Path("align_macho_text.py"), Path("summarize_direct_origin_pairs.py"),
    Path("audit_shared_right_lane_products.py"), Path("time_recovered_matrix.py"),
    Path("check_sparse_placement.py"), Path("report_matched_iteration.py"),
    Path("run_direct_origin_pairs.py"), Path("verify_neighbor_guard_alignment.py"),
    Path("verify_overlapping_paired.py"), Path("count_overlapping_origins.py"),
    Path("attribute_origin_remainders.py"), Path("consecutive-origins-md-grid-profile/remainder-shares.json"), Path("profile_md_grid.py"), Path("audit_md_grid_timed_words.py"), Path("profile_origin_pairs.py"),
    Path("consecutive-origins-md-grid-profile/results.json"), Path("consecutive-origins-md-grid-profile/timed-word-audit.json"),
    Path("consecutive-origins-md-grid-profile/paired-shares.json"), Path("consecutive-origins-overlap-census.json"),
    Path("plan_direct_origin_pairs.py"), Path(stem+"-parent"), Path("prepare_direct_origin_pairs.py"), Path("check_overlapping_memo.py"),
    Path(stem + "-arithmetic.log"),
    *proof.glob("*.json"), *proof.glob("*.asm"), *proof.glob("*.patch"),
]
if selected:
    files.extend([selection, Path("select_direct_origin_pairs.py"),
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
