"""Run the published baseline's exact native checks and the four planned placements."""
import json
from pathlib import Path
import re
import subprocess

stem = "full-domain-schedule"
parent = Path(stem+"-parent").read_text().strip()
records = [json.loads(line) for line in Path(stem+"-tests-build.jsonl").read_text().splitlines()]
assert records[-1] == {"reason": "build-finished", "success": True}
[runner] = [
    item["executable"] for item in records
    if item.get("reason") == "compiler-artifact" and
    item["target"]["name"] == "mech_gpu" and item.get("executable")
]
previous = Path(parent+"-tests.log").read_text()
tests = re.findall(r"^test (\S+) \.\.\. ok$", previous, re.M)
assert len(tests) == len(set(tests)) == 631
with Path(stem+"-tests.log").open("x") as log:
    subprocess.run([runner, "--test-threads=1", "--exact", *tests], stdout=log, stderr=log, check=True)
with Path(stem+"-proof-test.log").open("x") as log:
    extras = re.findall(r"^test (\S+) \.\.\. ok$", Path(parent+"-proof-test.log").read_text(),re.M)
    assert len(extras)>=9 and len(extras)==len(set(extras))
    names=['record_cursor_visits_disjoint_overlapping_and_single_ranges_in_order','first_comparison_must_settle_both_origin_lanes']
    new=[name for name in names if not any(t.endswith('::'+name) for t in extras)]
    assert not new
    new=['only_strict_counted_subspans_use_local_placement']
    for test in [*extras,*new]:
        subprocess.run([runner, test], stdout=log, stderr=log, check=True)


def recipe(script, *args, log):
    with Path(f"{stem}-{log}.log").open("x") as output:
        subprocess.run(["python3", script, *args], stdout=output, stderr=output, check=True)


assert "631 passed; 0 failed" in Path(stem+"-tests.log").read_text()
assert Path(stem+"-proof-test.log").read_text().count("1 passed; 0 failed")==len(extras)+len(new)
for suffix, filename in (
    ("qualified", "qualification.json"), ("memo-direct", "results.json"), ("replay", "results.json"),
):
    assert Path(f"{stem}-{suffix}", filename).is_file()
recipe(
    "time_recovered_matrix.py", "--accepted", parent+"-qualified", "--candidate", stem+"-qualified",
    "--out", stem+"-matched", "--baseline-compiler", parent+"-compiler", "--candidate-compiler",
    stem+"-compiler", "--match-changed-entry", log="timing",
)
for size in ("small",):
    placement = f"placement-md-grid-{size}"
    recipe("check_sparse_placement.py", f"{stem}-{placement}", "--baseline", parent+"-qualified",
           "--candidate", stem+"-qualified", "--measurement", stem+"-matched/results.json",
           "--case", "md-grid/"+size, log=placement)
recipe("align_typed_fold_arithmetic.py", parent, stem, log="arithmetic")
recipe("audit_full_domain_schedule.py", stem, parent, "timing", log="timed-audit")
recipe("verify_neighbor_guard_alignment.py",stem,log="arithmetic-audit")
recipe("census_hit_path.py",stem,log="hits")
recipe("expanded_matched_plan.py",stem,log="precision")
subprocess.run(["python3", "summarize_full_domain_schedule.py", stem], check=True)
