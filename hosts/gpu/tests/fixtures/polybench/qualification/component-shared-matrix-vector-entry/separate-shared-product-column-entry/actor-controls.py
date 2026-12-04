"""Check the scoped entry against both previously timed artifacts."""
from common import *

cases = ["mvt", "bicg"]
wide = read(SCRATCH / "separate-shared-product-entry/qualified/arm/arm.json")
base = read(BASE)
scoped = read(HERE / "qualified/arm/arm.json")
proof = {}
unchanged = {"mvt": wide, "bicg": base}
for case in cases:
    proof[case] = {}
    for form in ("original", "decoded"):
        receipt = {}
        for label, arm in (("candidate", scoped), ("comparator", unchanged[case])):
            source = arm["inventory"]["cases"][case][form]
            whole = arm["boundary_workers"]["cases"][case][form]["whole"]
            receipt[label] = {
                "object": sha(valid(source["object"])),
                "entry": sha(valid(source["worker"])),
                "whole": sha(whole["argv"][0]),
            }
            assert receipt[label]["whole"] == whole["sha256"]
        proof[case][form] = {
            "same_workers": receipt["candidate"] == receipt["comparator"],
            "comparison_arm": "wide_candidate" if case=="mvt" else "accepted",
            **receipt,
        }
        if case == "bicg":
            assert proof[case][form]["same_workers"], (case, form, receipt)
write(HERE / "actor-controls.json", proof)
for case in cases:
    print(case, {form: r["same_workers"] for form,r in proof[case].items()}, flush=True)
