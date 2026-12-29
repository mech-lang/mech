"""Freeze the paired MD Grid improvement before holdout qualification."""
import json
import sys
from pathlib import Path

from recover_workers import digest, read

stem = sys.argv[1]
primary = Path(stem + "-matched/results.json")
layout_file = Path(stem + "-all-layouts.json")
qualification = Path(stem + "-qualified/qualification.json")
proof = Path(stem + "-proof")
replay = Path(stem + "-replay/results.json")
direct = Path(stem + "-memo-direct/results.json")
data, layouts = read(primary), read(layout_file)
cases = {f"md-grid/{size}" for size in ("small",)}
assert set(layouts) == {f"{case}/{lane}" for case in cases for lane in ("whole", "entry")}
plan=read(Path(stem+'-experiment-plan.json'))
assert plan['expected']==digest(proof/'expected.json')
expect=read(proof/'expected.json')
q=read(qualification)
assert len(expect)==len(q)==30
for case,forms in q.items():
    for form in ('original','decoded'):
        assert forms[form]['object_sha256']==expect[case][form]['object']
        for lane in ('entry','whole'):
            assert forms[form]['qualified'][lane]['binary_sha256']==expect[case][form][lane]
assert read(proof/'independent-ratios.json')['checked']==1536
assert len(read(proof/"alignment.json"))==2
assert len(read(qualification))==30
assert all(row["B"]["descriptor_checks"]["proof_visits"]==1 == row["A"]["descriptor_checks"]["proof_visits"] and row["A"]["clipping"]["on_miss"] and not row["B"]["clipping"]["on_miss"] and row["B"]["scratch"]==0
           and row["schedule"]["after"]["logical_members"] == row["schedule"]["before"]["logical_members"]
           for row in read(proof / "emitted.json").values())
assert sum(read(replay).values())==162
assert sum(row["after"]["cases"] for row in read(direct).values()) == 512
assert "631 passed; 0 failed;" in Path(stem + "-tests.log").read_text()
ext=Path(stem+"-proof-test.log").read_text()
prev=Path(Path(stem+"-parent").read_text().strip()+"-proof-test.log").read_text()
for name in ("only_strict_counted_subspans_use_local_placement","record_cursor_visits_disjoint_overlapping_and_single_ranges_in_order","first_comparison_must_settle_both_origin_lanes"):
    assert name+" ... ok" in ext
assert ext.count("1 passed; 0 failed;")==1+prev.count("1 passed; 0 failed;")
assert {case for case, row in read(Path(stem+"-probe-objects/results.json")).items()
        if row["changed"]} == cases
assert set(read(proof/"emitted.json")) == cases
improved = sorted(k for k,v in layouts.items() if v["ci95"][0]>1)
regressed = sorted(k for k,v in layouts.items() if v["ci95"][1]<1)
assert not regressed
assert all(r["blocks"]==192 for r in layouts.values())
assert read(Path(stem+"-precision/results.json"))["observations_sha256"]==digest(Path(stem+"-precision/observations.jsonl"))
reason = ("Restored the historical full-domain object and preserved the other 29 objects exactly. Supported gains across four placements in " + (", ".join(improved) or "neither boundary") +
          ". Confirmed losses in the changed code: " + (", ".join(regressed) or "none") + ". " + sys.argv[2])
with Path(stem+"-selection.json").open("x") as out:
    json.dump(dict(baseline=data["baseline"], candidate=data["candidate"],
                   frozen_before_holdout=True,
                   optimization_result_sha256=digest(primary),
                   qualification_sha256=digest(qualification),
                   emitted_sha256=digest(proof/"emitted.json"), timed_sha256=digest(proof/"timed.json"),
                   all_layouts_sha256=digest(layout_file), recovery_sha256=digest(replay),
                   direct_checks_sha256=digest(direct), reason=reason,
                   alignment_sha256=digest(proof/"alignment.json"),
                   experiment_sha256=digest(Path(stem+"-experiment-plan.json"))), out, indent=2)
    out.write("\n")
print(reason, flush=True)
