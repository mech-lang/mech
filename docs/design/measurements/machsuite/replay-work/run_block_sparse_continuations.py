"""Run the published baseline's exact native checks and the four planned placements."""
import json
from pathlib import Path
import re
import subprocess

stem = "block-sparse-continuations"
parent = "complete-span-progress"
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
    subprocess.run([runner, "--exact", *tests], stdout=log, stderr=log, check=True)
with Path(stem+"-proof-test.log").open("x") as log:
    for test in (
        "fixed_folds_visit_each_pending_lane_across_complete_and_partial_masks",
        "row_major_reindex_checks_affine_intermediates_and_both_source_selectors",
        "halfword_sums_count_repeated_inputs_and_leave_products_wide",
        "balanced_additions_keep_shared_terms_and_the_original_checked_range",
    ):
        subprocess.run([runner, test], stdout=log, stderr=log, check=True)


def recipe(script, *args, log):
    with Path(f"{stem}-{log}.log").open("x") as output:
        subprocess.run(["python3", script, *args], stdout=output, stderr=output, check=True)


for suffix, filename in (
    ("qualified", "qualification.json"), ("direct", "results.json"), ("replay", "results.json"),
):
    assert Path(f"{stem}-{suffix}", filename).is_file()
assert "631 passed" in Path(stem+"-tests.log").read_text()
assert Path(stem+"-proof-test.log").read_text().count("1 passed; 0 failed") == 4
assert Path(stem+"-proof/emitted.json").exists()
recipe(
    "time_recovered_matrix.py", "--accepted", parent+"-qualified", "--candidate", stem+"-qualified",
    "--out", stem+"-matched", "--baseline-compiler", parent+"-compiler", "--candidate-compiler",
    stem+"-compiler", "--match-changed-entry", log="timing",
)
for size in ("small", "stock"):
    placement = f"placement-{size}"
    recipe("check_sparse_placement.py", f"{stem}-{placement}", "--baseline", parent+"-qualified",
           "--candidate", stem+"-qualified", "--measurement", stem+"-matched/results.json",
           "--case", "ellpack/"+size, log=placement)
recipe("align_rebased_stencil_arithmetic.py", parent, stem, log="arithmetic")
recipe("audit_block_sparse_continuations.py", stem, log="timed-audit")
subprocess.run(["python3", "summarize_all_block_sparse_layouts.py", stem], check=True)
