"""Summarize and retain the fixed-width sparse gather comparison."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_matched_iteration import geomean, make_table, speedup

cli = ArgumentParser(description=__doc__)
cli.add_argument("trial")
cli.add_argument("parent")
cli.add_argument("--decision", required=True)
cli.add_argument("--schedule", choices=("full-width", "vector-suffix", "integer-suffix"), default="full-width")
args = cli.parse_args()
stem = args.trial
parent = args.parent
lanes = (("whole", "Complete call"), ("entry", "Compiled entry"))
sizes = ("small", "stock", "large")
measure = Path(stem + "-matched")
main = read(measure / "results.json")
assert main["plan_sha256"] == digest(measure / "plan.json")
assert main["observation_sha256"] == digest(measure / "observations.jsonl")
phys = read(Path(stem + "-proof/results.json"))
qualified = read(Path(stem + "-qualified/qualification.json"))
assert len(qualified) == 30
assert all(len(case["timed"]) == 6 for case in phys.values())
assert "628 passed; 0 failed;" in Path(stem + "-tests-summary.log").read_text()
other = ("typed-direct", "prefix-replay", "core-replay")
totals = {key: sum(row["cases"] for row in read(Path(stem + "-" + key, "results.json")).values())
          for key in other}
assert totals == dict(zip(other, (190_512, 1356, 1734), strict=True))
parts = {side: sum(all(main[lane]["cases"][k][side]["ci95"][1] < 1 for lane, _ in lanes)
                   for k in main["entry"]["cases"]) for side in ("baseline", "candidate")}
if args.schedule == "full-width":
    heading = "# ELLPACK full-width ordered row pairs"
    implementation = ("The fast path retains the original key checks, ordered arithmetic, and final private stores. "
        "It runs every term without the zero-padding scan for paired rows. An unordered result uses the original scalar route.")
else:
    heading = "# ELLPACK row-local padding"
    registers = "SIMD" if args.schedule == "vector-suffix" else "integer"
    implementation = (f"The compiler keeps suffix records in {registers} registers. Each remaining suffix check "
        "proves that all omitted weights are canonical positive zero and all omitted keys are zero. "
        "The shortened row executes the first signed-zero addition and checks its result before publication. "
        "The previous row implementation replays an unordered result.")
lines = [
    heading, "",
    f"Compared compiler commits {main['baseline'][:10]} and {main['candidate'][:10]}",
    "against strict Clang 23.1.4 C on Apple M3.", "",
    args.decision, "",
    "All 30 original and decoded cases matched C, and only the three ELLPACK objects changed. "
    "All 628 focused tests, 190,512 direct cases, and 3,090 linked checks passed. " + implementation,
    "",
    "| Optimization set | Previous ratio | New ratio | Speedup | Below C at upper 95% bound |",
    "| --- | ---: | ---: | ---: | ---: |",
]
for lane, title in lanes:
    cases = main[lane]["cases"].values()
    a, b, s = (geomean(rec[key]["ratio"] for rec in cases) for key in ("baseline", "candidate", "speedup"))
    counts = [sum(rec[key]["ci95"][1] < 1 for rec in cases) for key in ("baseline", "candidate")]
    lines.append(f"| {title} | {a:.3f}× | {b:.3f}× | {speedup(s)} | {counts[0]}/30 → {counts[1]}/30 |")
lines.extend(["", f"{parts['baseline']}/30 → {parts['candidate']}/30 pass both boundaries.", "",
              "## ELLPACK at matched addresses", "",
              "| Size | Boundary | Placement | Previous ratio | New ratio | Speedup and 95% interval |",
              "| --- | --- | --- | ---: | ---: | ---: |"])
for size in sizes:
    alternate = read(Path(stem + "-placement-" + size, "results.json"))
    for lane, title in lanes:
        matched = main[lane]["cases"]["ellpack/" + size]
        all_rows = [("Primary", matched), *alternate[lane]["placement"].items()]
        for placement, row in all_rows:
            interval = row["speedup"]["ci95"]
            effect = f"{speedup(row['speedup']['ratio'])} ({speedup(interval[0])} to {speedup(interval[1])})"
            lines.append(f"| {size.title()} | {title} | {placement} | "
                         f"{row['baseline']['ratio']:.3f}× | {row['candidate']['ratio']:.3f}× | {effect} |")
hot = Path(stem + "-hot-address/results.json")
if hot.exists():
    diagnostics = read(hot)
    assert diagnostics["plan_sha256"] == digest(hot.with_name("plan.json"))
    assert diagnostics["observations_sha256"] == digest(hot.with_name("observations.jsonl"))
    lines.extend(["", "## Exact loop address", "",
                  "| Size | Boundary | Previous ratio | New ratio | Speedup and 95% interval |",
                  "| --- | --- | ---: | ---: | ---: |"])
    for case, row in sorted(diagnostics["cases"].items()):
        size, lane = case.split("/")[1:]
        title = dict(lanes)[lane]
        interval = row["speedup"]["ci95"]
        effect = f"{speedup(row['speedup']['ratio'])} ({speedup(interval[0])} to {speedup(interval[1])})"
        lines.append(f"| {size.title()} | {title} | {row['baseline']['ratio']:.3f}× | "
                     f"{row['candidate']['ratio']:.3f}× | {effect} |")
    stage_dirs = [(size, Path(stem + "-complete-stages-" + size)) for size in ("stock", "large")]
    stage_dirs = [(size, folder) for size, folder in stage_dirs if (folder / "results.json").exists()]
    if stage_dirs:
        lines.extend(["", "Separately marked complete-call phases use the same numerical words. "
                      "The phase clocks change the wrapper and serve as diagnostics."])
    for size, stage_dir in stage_dirs:
        stages = read(stage_dir / "results.json")
        assert stages["plan_sha256"] == digest(stage_dir / "plan.json")
        assert stages["observation_sha256"] == digest(stage_dir / "observations.jsonl")
        for mode, values in sorted(stages["cases"].items()):
            native = values["entry_in_complete"]
            a,lo,hi = (100*r for r in (native["contribution"], *native["contribution_ci95"]))
            lines.append(f"- {size.title()} aligned {mode} native contribution to the previous complete call "
                         f"{a:+.1f}% ({lo:+.1f}% to {hi:+.1f}%).")
reciprocal = Path(stem + "-hot-address-reciprocal/results.json")
if reciprocal.exists():
    checksum = read(reciprocal)
    assert checksum["plan_sha256"] == digest(reciprocal.with_name("plan.json"))
    assert checksum["observations_sha256"] == digest(reciprocal.with_name("observations.jsonl"))
    lines.extend(["", "## Matched at the trial's main loop address", "",
                  "| Size | Boundary | Previous ratio | New ratio | Speedup and 95% interval |",
                  "| --- | --- | ---: | ---: | ---: |"])
    for case, row in sorted(checksum["cases"].items()):
        size, lane = case.split("/")[1:]
        interval = row["speedup"]["ci95"]
        effect = f"{speedup(row['speedup']['ratio'])} ({speedup(interval[0])} to {speedup(interval[1])})"
        lines.append(f"| {size.title()} | {dict(lanes)[lane]} | {row['baseline']['ratio']:.3f}× | "
                     f"{row['candidate']['ratio']:.3f}× | {effect} |")
control_flow = Path(stem + "-control-flow-diagnostic/results.json")
if control_flow.exists():
    comparison = read(control_flow)
    assert comparison["plan_sha256"] == digest(control_flow.with_name("plan.json"))
    assert comparison["observations_sha256"] == digest(control_flow.with_name("observations.jsonl"))
    lines.extend(["", "## Separate comparison between the two unpublished suffix schedules", "",
                  "The first suffix trial is the comparator below. Both public entries and both loop starts match.",
                  "",
                  "| Size | Boundary | First trial ratio | Revised ratio | Speedup and 95% interval |",
                  "| --- | --- | ---: | ---: | ---: |"])
    for case, row in sorted(comparison["cases"].items()):
        size, lane = case.split("/")[1:]
        interval = row["speedup"]["ci95"]
        effect = f"{speedup(row['speedup']['ratio'])} ({speedup(interval[0])} to {speedup(interval[1])})"
        lines.append(f"| {size.title()} | {dict(lanes)[lane]} | {row['baseline']['ratio']:.3f}× | "
                     f"{row['candidate']['ratio']:.3f}× | {effect} |")
lines.extend(["", "## Verified instructions", "",
              "Every linked numerical instruction matches the emitted object. Public entries and leaf starts "
              "were placed at the same addresses within each comparison. The loop offsets within those leaves differ.",
              "",
              "| Size | Row instructions | Gathers | Output stores | Leaf bytes |",
              "| --- | ---: | ---: | ---: | ---: |"])
for size in sizes:
    row = phys["ellpack/" + size]
    old_env, new = (row[key] for key in ("baseline", "candidate"))
    old = old_env.get("full", old_env.get("rows"))
    gathers = old.get("value_loads", old.get("gathers"))
    stores = old.get("writes", old.get("rows"))
    size_bytes = old_env.get("bytes", old_env.get("leaf_bytes"))
    lines.append(f"| {size.title()} | {old['instructions']:,} → {new['instructions']:,} | "
                 f"{gathers:,} → {new['gathers']:,} | {stores:,} → {new['stores']:,} | "
                 f"{size_bytes:,} → {new['leaf_bytes']:,} |")
lines.extend(["", "## All optimization cases", "", *make_table(main), ""])
report = Path.cwd().parent / (stem + "-trial.md")
report.write_text("\n".join(lines))
inputs = {report.name: report}
scripts = ("report_full_width_ordered_pairs.py", "audit_full_width_ordered_pairs.py",
           "compare_sparse_hot_addresses.py", "compare_sparse_stages.py", "align_macho_text.py",
           "census_ellpack_suffix_groups.py", "share_prefetched_row_pairs.py",
           "install_short_gather_rows.py", "compact_short_gather_loop.py", "pin_short_gather_cursor.py",
           "compare_short_row_control_flow.py",
           "test_full_width_ordered_pairs.py", "profile_published_ellpack.py", "shared-gather-prefix-direct.py",
           "probe_changed_window_objects.py", "recover_workers.py", "time_recovered_matrix.py",
           "check_sparse_placement.py", "report_matched_iteration.py", "verify_gather_prefix.py",
           "verify_gather_span.py", "short-sparse-key-gate-proof/results.json",
           "streamed-padding-keys-proof/results.json", "paired-neighbor-origins-ellpack-entry-profile-verified/results.json")
inputs.update({path: Path(path) for path in scripts})
for path in Path.cwd().glob(stem + "*"):
    if path.is_file() and path.suffix in (".log", ".patch", ".json", ".jsonl"):
        if not path.name.endswith("-archive.log"):
            inputs[path.name] = path
for trial in (stem, parent):
    for name in ("commit", "driver-link.json", "provenance.json"):
        receipt = Path(trial + "-compiler", name)
        inputs[str(receipt)] = receipt
for suffix in ("proof", "probe-objects", "qualified", "matched", "hot-address", "hot-address-reciprocal",
               "control-flow-diagnostic",
               "complete-stages-stock", "complete-stages-large", *other,
               *("placement-" + size for size in sizes)):
    folder = Path(stem + "-" + suffix)
    for file in folder.rglob("*"):
        if not file.is_file() or "compact_runtime" in file.parts:
            continue
        if suffix in other and file.name != "results.json":
            continue
        if file.name in ("results.json", "plan.json", "qualification.json", "observations.jsonl"):
            inputs[str(file)] = file
        elif file.suffix in (".json", ".asm", ".o", ".stderr") and (
                "ellpack" in file.parts or suffix == "proof"):
            inputs[str(file)] = file
archive = report.with_name(stem + "-diagnostic.tar.gz")
with tarfile.open(archive, "w:gz", compresslevel=4) as out:
    for name, file in sorted(inputs.items()):
        out.add(file, arcname=name, recursive=False)
with tarfile.open(archive) as out:
    assert len(out.getmembers()) == len(inputs)
    for member in out.getmembers():
        assert member.isfile() and out.extractfile(member).read() == inputs[member.name].read_bytes()
print(archive.name, len(inputs), "verified members", digest(archive))
