"""Verify and report reuse of retired boxed owner descriptors."""
from argparse import ArgumentParser
from pathlib import Path

from recover_workers import digest, read
from report_even_column_bands import aggregate, comparison
from report_matched_iteration import make_table, speedup, verified
from report_staged_signed_peaks import archive

p = ArgumentParser(description=__doc__)
p.add_argument("stem")
p.add_argument("parent")
p.add_argument("decision")
a = p.parse_args()
stem = a.stem
selection = Path(stem + "-selection.json")
chosen = selection.is_file()
main = Path(stem + "-matched")
data = verified(main, selection) if chosen else read(main/"results.json")
assert data["plan_sha256"] == digest(main/"plan.json")
assert data["observation_sha256"] == digest(main/"observations.jsonl")
assert len(read(Path(stem + "-qualified/qualification.json"))) == 30
checks = Path(stem + "-tests.log").read_text()
assert "631 passed; 0 failed" in checks
for records in (1, 12):
    check = Path(f"{stem}-runtime-check/all-{records}.log").read_text()
    assert "45 passed; 0 failed" in check
    assert "loop_backing_reuses_a_retired_exact_payload_and_keeps_live_owners_disjoint ... ok" in check
publication = [read(Path(stem + "-" + name + "/results.json"))
               for name in ("publication", "cached-publication")]
assert all(sum(len(row["automatic_after"]) for row in report.values()) == 114
           for report in publication)
paths = [Path(name + "-owner-allocation-proof/census.json") for name in (a.parent, stem)]
before, after = map(read, paths)
proof = read(Path(stem + "-proof/timed.json"))
assert len(proof["primary"]) == 60 and len(proof["alternate"]) == 12
where = Path(stem + "-aligned-dot")
aligned = read(where/"results.json") if (where/"results.json").is_file() else None
if aligned is not None:
    assert aligned["plan_sha256"] == digest(where/"plan.json")
    assert aligned["observation_sha256"] == digest(where/"observations.jsonl")

lines = [f"# Reuse of retired numeric owner records at {data['candidate'][:10]}", "",
         a.decision, "",
         f"Paired with fresh {data['baseline'][:10]} and strict Clang 23.1.4 C on Apple M3. "
         "There are 48 matched blocks per boundary for every case, and each original and "
         "decoded artifact matches the frozen C output. All 631 focused checks and "
         "all linked Backprop publication and recovery comparisons pass.",
         "The parallel suite had one retained-map resource-limit assertion fail. It passed "
         "twice in isolation on the same test binary, and the full serial rerun passed before timing.",
         "",
         "The invocation cache retains a boxed descriptor with its exact-size retired payload. "
         "Any later owner still initializes and registers a complete fresh logical record. "
         "Descriptors borrowed from the caller remain in their original storage. A cache miss "
         "uses the original allocation path. The eight-entry payload and size limits stay in force.",
         "",
         "| Backprop | Logical requests | Fresh individual payload allocations | "
         "Fresh boxed descriptors | Reused boxed descriptors |",
         "| --- | ---: | ---: | ---: | ---: |"]
for size in ("small", "stock", "large"):
    case = "backprop/" + size
    old, new = before[case], after[case]
    assert all(old[k] == new[k] for k in ("output_sha256", "object_sha256", "examples",
                                          "allocator_calls", "recycled"))
    assert old["boxed_descriptors"] == new["boxed_descriptors"] + new["reused_descriptors"]
    lines.append(f"| {size} | {20 * old['examples']:,} | {new['allocator_calls']:,} | "
                 f"{old['boxed_descriptors']:,} → {new['boxed_descriptors']:,} | "
                 f"{new['reused_descriptors']:,} |")
lines.extend(["", "| Backprop | Boundary | Primary Mech/C and speedup | Same entry 0x2e00 | "
              "Same entry 0x2e80 | Same numerical leaf |",
              "| --- | --- | --- | --- | --- | --- |"])
for lane, name in (("whole", "Complete call"), ("entry", "Compiled entry")):
    for case in sorted(after, key=lambda c: -data[lane]["cases"][c]["candidate"]["ratio"]):
        size = case.rsplit("/", 1)[1]
        alternate = read(Path(stem + "-placement-" + size + "/results.json"))
        primary = data[lane]["cases"][case]
        records = [primary, *(alternate[lane]["placement"][pad] for pad in ("2e00", "2e80"))]
        pair = proof["primary"][f"{case}/{lane}"]
        same = pair["A"]["dot"]["address"] == pair["B"]["dot"]["address"]
        checked = comparison(aligned["cases"][f"{lane}/{case}"]) if aligned else (
            "Primary" if same else "Unavailable"
        )
        lines.append("| " + " | ".join([size, name, *map(comparison, records), checked]) + " |")
summary = read(Path(stem + "-layout-stratified.json"))
lines.extend(["", "## Equal weight across matched placements", "",
              "| Case and boundary | Speedup and 95% interval |", "| --- | --- |"])
for name, row in summary.items():
    _, size, lane = name.split("/")
    lo, hi = map(speedup, row["ci95"])
    lines.append(f"| {size} {'complete' if lane=='whole' else 'entry'} | "
                 f"{speedup(row['ratio'])} ({lo} to {hi}) |")
lines.extend(["", "## Other measured changes", "",
              "| Case | Boundary | Fixed root 0x2e00 | Fixed root 0x2e80 |",
              "| --- | --- | --- | --- |"])
for folder in sorted(Path.cwd().glob(stem + "-regression-*")):
    path = folder / "results.json"
    if not path.is_file():
        continue
    r = read(path)
    plan = read(folder/"plan.json")
    assert r["observations_sha256"] == digest(folder/"observations.jsonl")
    assert r["plan_sha256"] == digest(folder/"plan.json")
    for lane, label in (("whole", "Complete call"), ("entry", "Compiled entry")):
        values = [comparison(r[lane]["placement"][pad]) for pad in ("2e00", "2e80")]
        lines.append("| " + " | ".join([plan["case"], label, *values]) + " |")
where = Path(stem + "-aligned-regression-leaves")
if (where/"results.json").is_file():
    r = read(where/"results.json")
    assert r["plan_sha256"] == digest(where/"plan.json")
    assert r["observation_sha256"] == digest(where/"observations.jsonl")
    lines.extend(["", "Matched internal function placement on two byte-identical numerical Objects.", "",
                  "| Case and boundary | Mech/C and speedup |", "| --- | --- |"])
    lines.extend(f"| {case} | {comparison(row)} |" for case,row in sorted(r["cases"].items()))
stages = Path(stem + "-ellpack-stages")
if (stages/"results.json").is_file():
    r = read(stages/"results.json")
    assert r["plan_sha"] == digest(stages/"plan.json")
    assert r["observations_sha"] == digest(stages/"observations.jsonl")
    actors = read(stages/"plan.json")["actors"]
    assert actors["A"]["leaf_address"] == actors["B"]["leaf_address"]
    lines.extend(["", "## Stock ELLPACK instrumented complete-call stages", "",
                  "A separate diagnostic aligns the numerical leaf and records the three "
                  "stages using the same complete-call wrapper boundaries.",
                  "",
                  "| Stage | Speedup and paired 95% interval |",
                  "| --- | --- |"])
    for stage,row in r["stages"].items():
        lo,hi = map(speedup, row["ci95"])
        lines.append(f"| {stage} | {speedup(row['speedup'])} ({lo} to {hi}) |")
lines.extend(["", "## Optimization set", "", *aggregate(data), "", *make_table(data)])
if chosen:
    holdout = verified(Path(stem + "-holdout-matched"), selection, holdout=True)
    lines.extend(["", "## Frozen holdout", "", *aggregate(holdout), "", *make_table(holdout)])
target = Path.cwd().parent / (stem + ("-timings.md" if chosen else "-trial.md"))
target.write_text("\n".join(lines) + "\n")
archive(stem, target, chosen, extra=(
    stem + ".patch", "recycle-loop-owner-records-edit.py", "census_loop_owner_records.py",
    "verify_backprop_publication.py", "verify_backprop_cached_publication.py",
    "audit_retired_loop_payloads.py", "align_recurrent_matrix_dot.py",
    "report_recycled_loop_owners.py", *map(str, paths),
    stem + "-runtime-check/all-1.log", stem + "-runtime-check/all-12.log",
    "align_recycled_owner_regressions.py", "compare_halfword_pack_placement.py",
    "diagnose_recycled_owners_ellpack.py", "diagnose_sparse_tail_stages.py",
    stem + "-proof/regression-leaves.json",
))
