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
assert len(census) == 3 and len(layouts) == 6
assert len(read(proof / "timed.json")["primary"]) == 6
assert len(read(proof / "timed.json")["alternate"]) == 12
tests = Path(stem + "-tests.log")
assert "631 passed; 0 failed;" in tests.read_text()
ext=Path(stem+"-proof-test.log").read_text()
prev=Path(Path(stem+"-parent").read_text().strip()+"-proof-test.log").read_text()
for name in ("fixed_index_requires_the_complete_cursor_set","record_cursor_visits_disjoint_overlapping_and_single_ranges_in_order","first_comparison_must_settle_both_origin_lanes"):
    assert name+" ... ok" in ext
assert ext.count("1 passed; 0 failed;")==1+prev.count("1 passed; 0 failed;")
replay = Path(stem + "-replay/results.json")
direct = Path(stem + "-memo-direct/results.json")
assert sum(read(replay).values()) == 162
assert sum(row["after"]["cases"] for row in read(direct).values()) == 512
cases = ("md-grid/small", "md-grid/stock", "md-grid/large")
assert set(cases) == set(census)
notes = [
    "For a common fixed index and the same set of fixed and cursor streams, the compiler compares the zero-based offset with their minimum length once. It combines that result with the existing admission branch. Other accesses retain the independent checks. No matrix data are read before the descriptor, offset and reached-range checks pass.",
    "Another 596 checks cover sparse and malformed inputs and recovery on the next valid call.",
    "The original and decoded forms matched all 30 strict C references. Frozen Mech, Clang binary, C source, header, input and fixture hashes match across the optimization set. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.",
    "An additional 570 paired replay checks vary empty, first-active and last-active grids with shortened spans. Status, origin, output bytes, allocation attempts, request counts, copied bytes and subsequent valid calls agree.",
    "An independent reference checks 792 queries with one stream shortened in turn, every final position in the admitted range, one-past-end and invalid indices. Empty folds must remain successful. Failed calls preserve their exact origin, leave output untouched and clean up.",
    args.decision,
]

report = Path("..", stem + ("-timings.md" if selected else "-trial.md"))
if selected:
    render(Namespace(stem=stem, note=notes, earlier=None))
else:
    lines = [
        "# Use one admission predicate for a shared fixed index", "",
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
    "Individual placement columns use the 48 common blocks. The pooled effect uses all 192 blocks per placement from the prespecified schedule. The final interval "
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
          "| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |",
          "| --- | --- | ---: | ---: | ---: | ---: |"]
for case in cases:
    fixed = read(Path(stem + "-placement-" + case.replace("/", "-") + "/results.json"))
    for lane in LANES:
        v = (data[lane]["cases"][case], *fixed[lane]["placement"].values(),
             measured["cases"][lane + "/" + case])
        before, after = (geomean(row[role]["ratio"] for row in v) for role in ("baseline", "candidate"))
        result = layouts[case + "/" + lane]
        before,after=(result["mech_c"][name]["ratio"] for name in ("baseline","candidate"))
        assert abs(before/after-result["ratio"])<1e-9 and result["blocks"]==192
        lines.append(f"| {case} | {labels[lane]} | {before:.3f}× | {after:.3f}× | {band(result)} | {result['mech_c']['candidate']['ci95'][1]:.4f}× |")

assert len(read(proof / "alignment.json"))==6
lines.extend(("", "## Traversal work", "",
              "Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Member order and all logical visits agree. Mixed guard lanes count all lanes of a group requiring further tests. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.", "",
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
    lines.append(f"| {case} | {t['after'].get('groups_3',0)} | {delta('groups_1')} | {delta('member_visits')} | {delta('guard_lanes')} | {before} → {after} | {x} → {y} | {old_bytes:,} → {new_bytes:,} |")
lines += ["", "## Common fixed index", "", "The same three lengths used for the cursor bound also admit every fixed read. The new predicate is part of the existing entry branch. Counts cover active queries only.", "", "| Case | Queries | Bounds comparisons | Separate branches removed |", "| --- | ---: | ---: | ---: |"]
for case in cases:
    q=census[case]["B"]["clipping"]["starts"]
    lines.append(f"| {case} | {q:,} | {3*q:,} → {q:,} | {3*q:,} |")
lines += ["", "## Schedule construction", "", "Counts use the checked origin and occupancy order in each frozen fixture and the location of the unsigned lower and upper selects relative to the schedule hit branch. Two-origin pointer reloads count all visits, including mixed outcomes. Eliminated copy traffic includes the source reads and private writes, excluding useful reads common to both versions.", "",
          "| Case | Clipped boxes | Endpoint selects saved | Two-origin pointer reloads | Stack frame (B) | Code (B) | Copy traffic removed (B) | Extra ranges |",
          "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"]
for case in cases:
    r=census[case]; a,b=(r[role]['clipping']['evaluations'] for role in 'AB')
    def field(key):
        return f"{r['A'][key]:,} → {r['B'][key]:,}"
    lines.append(f"| {case} | {a} → {b} | {6*(a-b):,} | {field('pointer_reads')} | {field('stack')} | {field('code')} | {r['costs'].get('packed_read_and_write_bytes',0):,} | {r['costs'].get('extra_ranges_without_packing',0)} |")
if (proof/'active-hits.json').exists():
    path_summary=read(proof/'active-hits.json')
    lines+=["","## Verified lookup path","","Counts cover an active origin through a schedule hit. They exclude misses and later numerical work. The last column shows separate stream pointer traffic in the shorter SIMD loop. All counted instructions match the measured primary binaries at both boundaries.","",
            "| Case | Hits | Instructions per hit | Stack bytes per hit | Pointer reload bytes in the shorter loop |","| --- | ---: | ---: | ---: | ---: |"]
    for case in cases:
        a,b=(path_summary[case][r] for r in 'AB')
        assert a['hits']==b['hits']
        lines.append(f"| {case} | {a['hits']} | {a['instructions']} → {b['instructions']} | {a['stack_bytes']} → {b['stack_bytes']} | {a['reloads']*8:,} → {b['reloads']*8:,} |")
lines += ["","## Common range transitions","", "The census includes only a wide group ending in a uniform update with another nonempty record following it. Counts exclude final exits and mixed guard continuations. Disassembly and timed words agree on the transition paths as well as the arithmetic loops.", "",
          "| Case | Transitions | Instructions per transition | Total vector stack traffic in transitions (B) |",
          "| --- | ---: | ---: | ---: |"]
for case in cases:
    row=census[case]
    n=row["A"]["visits"]
    x,y=(row[role]["continuation"] for role in "AB")
    lines.append(f"| {case} | {n:,} | {x['instructions']} → {y['instructions']} | {n*x['vector_stack_bytes']:,} → {n*y['vector_stack_bytes']:,} |")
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
    report, tests, replay, direct, Path("prepare_overlapping_memo.py"), Path("consecutive-origins-proof/emitted.json"), Path("edit_continuous_ranges.py"), Path("continuous-ranges-records.rs"), Path("census_origin_transitions.py"), Path(Path(stem+"-parent").read_text().strip()+"-probe-objects/results.json"),
    Path(stem + "-experiment-plan.json"), Path(stem + "-direct.log"), Path(stem + "-proof-test.log"), Path(stem + "-tests-build.jsonl"),
    Path(stem + "-compiler/provenance.json"), Path(stem + "-compiler/commit"),
    Path(stem + "-build.jsonl"),
    Path(stem + "-probe-objects/results.json"), Path(stem + "-qualified/qualification.json"),
    Path(stem + "-all-layouts.json"),
    Path(__file__), Path("audit_typed_fold_literals.py"), Path("audit_common_index.py"),
    Path("verify_md_grid_recovery.py"), Path("verify_common_packed.py"),
    Path("align_typed_fold_arithmetic.py"),
    Path("align_macho_text.py"), Path("summarize_common_index.py"),
    Path("audit_shared_right_lane_products.py"), Path("time_recovered_matrix.py"),
    Path("check_sparse_placement.py"), Path("report_matched_iteration.py"),
    Path("run_common_index.py"), Path("verify_neighbor_guard_alignment.py"),
    Path("verify_overlapping_paired.py"), Path("count_overlapping_origins.py"),
    Path("profile_md_grid.py"), Path("audit_md_grid_timed_words.py"), Path("profile_active_pairs.py"),
    Path("overlapping-origins-proof/emitted.json"), Path("consecutive-origins-overlap-census.json"),
    *(Path("continuous-ranges-md-grid-profile")/x for x in ("results.json","paired-shares.json","timed-word-audit.json")),
    Path("plan_common_index.py"), Path(stem+"-parent"), Path("prepare_common_index.py"), Path("continuous-ranges-proof/emitted.json"), Path("edit_common_index.py"), Path("census_mixed_origins.py"), Path("check_common_memo.py"),
    Path(stem + "-arithmetic.log"), Path("count_schedule_admission.py"), Path("common-index-schedule.rs"),
    *(Path("decisive-origin-pairs-md-grid-profile")/x for x in ("results.json","active-costs.json","timed-word-audit.json")),
    Path("attribute_active_range_costs.py"), Path("decisive-origin-pairs-md-grid-profile/admission.json"), *proof.glob("*.json"), *proof.glob("*.asm"), *proof.glob("*.patch"),
]
if selected:
    files.extend([selection, Path("select_common_index.py"),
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

assert sum(read(Path(stem+"-unused/results.json")).values())==570
files.extend([Path("audit_unused_schedule.py"),Path("verify_unused_schedule.py"),Path(stem+"-unused/results.json"),Path(stem+"-unused.log")])
files.extend([Path("count_miss_intervals.py"), Path(Path(stem+"-parent").read_text().strip()+"-matched/results.json"), Path("verify_sparse_counts.py"), Path(stem+"-sparse-counts/results.json"), Path(stem+"-sparse-counts.log")])
files.extend([Path('census_hit_path.py'),Path('audit_frozen_schedule.py'),Path('include_hit_path.py'),Path('document_short_reloads.py'),Path('audit_identical_holdout.py'),Path('report_intervals.py')])
files.extend([Path("expanded_matched_plan.py"),Path(Path(stem+"-parent").read_text().strip()+"-proof/emitted.json"),Path("census_last_single.py")])
assert digest(Path(stem+"-precision/plan.json"))==read(Path(stem+"-experiment-plan.json"))['precision_plan']
assert digest(Path(stem+"-precision/observations.jsonl"))==read(Path(stem+"-precision/results.json"))['observations_sha256']
assert len(read(proof/"frozen-source-audit.json"))==30
for name in ("observations.jsonl","plan.json","results.json"):
    files.append(Path(stem+"-precision")/name)
files.extend([Path("census_common_index.py"),Path("before-common-index-schedule.rs")])
files.extend([Path("audit_pooled_schedule.py"),Path("prepare_index_limits.py"),Path("verify_index_limits.py"),Path(stem+"-index-limits/results.json"),Path(stem+"-limits.log")])
assert digest(Path(stem+"-index-limits/results.json"))==read(Path(stem+"-experiment-plan.json"))['fixed_limits']
assert read(proof/"independent-ratios.json")["layouts_sha256"]==digest(Path(stem+"-all-layouts.json"))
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
