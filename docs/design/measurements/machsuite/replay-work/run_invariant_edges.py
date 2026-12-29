"""Run the published baseline's exact native checks and the four planned placements."""
import json
from pathlib import Path
import re
import subprocess

stem = "invariant-edges"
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
    for test in (
        "row_major_reindex_checks_affine_intermediates_and_both_source_selectors",
        "halfword_sums_count_repeated_inputs_and_leave_products_wide",
        "balanced_additions_keep_shared_terms_and_the_original_checked_range",
        "fixed_folds_visit_each_pending_lane_across_complete_and_partial_masks",
        "register_spans_preserve_reflection_and_each_inward_choice",
        "whole_row_lanes_cannot_overrun_inputs_or_the_reserved_bank",
        "four_selections_stay_inside_their_own_slices",
        "edge_identities_cover_the_complete_expression_and_shared_weights",
        *(("origin_memo_preserves_every_pending_lane_and_expires_at_the_last",) if parent in ("consecutive-origins","ready-high-cursors") else ()) ,
    ):
        subprocess.run([runner, test], stdout=log, stderr=log, check=True)


def recipe(script, *args, log):
    with Path(f"{stem}-{log}.log").open("x") as output:
        subprocess.run(["python3", script, *args], stdout=output, stderr=output, check=True)


assert "631 passed; 0 failed" in Path(stem+"-tests.log").read_text()
assert Path(stem+"-proof-test.log").read_text().count("1 passed; 0 failed")==8+int(parent in ("consecutive-origins","ready-high-cursors"))
for suffix, filename in (
    ("qualified", "qualification.json"), ("direct", "results.json"), ("replay", "results.json"),
):
    assert Path(f"{stem}-{suffix}", filename).is_file()
recipe(
    "time_recovered_matrix.py", "--accepted", parent+"-qualified", "--candidate", stem+"-qualified",
    "--out", stem+"-matched", "--baseline-compiler", parent+"-compiler", "--candidate-compiler",
    stem+"-compiler", "--match-changed-entry", log="timing",
)
for size in ("small", "stock", "large"):
    placement = f"placement-stencil3d-{size}"
    recipe("check_sparse_placement.py", f"{stem}-{placement}", "--baseline", parent+"-qualified",
           "--candidate", stem+"-qualified", "--measurement", stem+"-matched/results.json",
           "--case", "stencil3d/"+size, log=placement)
recipe("align_rebased_stencil_arithmetic.py", parent, stem, log="arithmetic")
recipe("audit_invariant_edges.py", stem, parent, "timing", log="timed-audit")
subprocess.run(["python3", "summarize_masked_window_edges.py", stem], check=True)
