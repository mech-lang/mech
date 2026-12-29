"""Freeze the paired Merge Sort improvement before holdout qualification."""
import json
import sys
from pathlib import Path

from recover_workers import digest, read

[stem] = sys.argv[1:]
primary = Path(stem + "-matched/results.json")
layout_file = Path(stem + "-all-layouts.json")
qualification = Path(stem + "-qualified/qualification.json")
proof = Path(stem + "-proof")
replay = Path(stem + "-replay/results.json")
direct = Path(stem + "-direct/results.json")
data, layouts = read(primary), read(layout_file)
cases = {f"merge/{size}" for size in ("small", "stock", "large")}
assert set(layouts) == {f"{case}/{lane}" for case in cases for lane in ("whole", "entry")}
assert any(row["ci95"][0] > 1 for row in layouts.values())
assert all(row["ci95"][1] > 1 for row in layouts.values())
assert len(read(proof/"alignment.json"))==6
assert len(read(qualification)) == 30
assert all(row["traffic"]["old_scratch_reads"] > 0 and row["traffic"]["new_scratch_reads"]==0
           and row["A"]["ops"] == row["B"]["ops"]
           for row in read(proof / "emitted.json").values())
assert sum(len(row) for row in read(replay).values()) == 48
assert sum(read(direct).values()) == 16_320
assert "631 passed; 0 failed;" in Path(stem + "-tests.log").read_text()
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 5
assert {case for case, row in read(Path(stem+"-probe-objects/results.json")).items()
        if row["changed"]} == cases
assert set(read(proof/"emitted.json")) == cases
aligned = read(Path(stem + "-aligned-arithmetic/results.json"))
for case in ("merge/stock", "merge/large"):
    fixed = read(Path(stem + "-placement-" + case.replace("/", "-") + "/results.json"))
    for lane in ("whole", "entry"):
        rows = [data[lane]["cases"][case], *fixed[lane]["placement"].values(),
                aligned["cases"][lane + "/" + case]]
        assert all(row[role]["ci95"][1] < 1 for row in rows for role in ("baseline", "candidate"))

reason = (
    "The preplanned four-placement comparison confirms a gain in the "
    "changed Merge Sort code. Stock and large preserve their parity "
    "confidence bounds. Only the three Merge Sort objects change and "
    "the exact typed source and fixtures are unchanged."
)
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
