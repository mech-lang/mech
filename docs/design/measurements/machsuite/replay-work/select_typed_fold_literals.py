"""Freeze the measured complete-call improvements before opening holdout."""
import json
from pathlib import Path

from recover_workers import digest, read

stem = "typed-fold-literals"
primary = Path(stem + "-matched/results.json")
layouts_file = Path(stem + "-all-layouts.json")
qualification = Path(stem + "-qualified/qualification.json")
proof = Path(stem + "-proof")
data, layouts = read(primary), read(layouts_file)
winners = {"md-grid/small/whole", "md/small/whole", "md/stock/whole"}
assert {key for key, row in layouts.items() if row["ci95"][0] > 1} == winners
assert all(row["ci95"][1] >= 1 for row in layouts.values())
assert len(read(qualification)) == 30
assert "631 passed; 0 failed;" in Path(stem + "-tests.log").read_text()
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 3
replays = {style: Path(stem+"-"+style+"/results.json") for style in (
    "grid-replay", "knn-replay", "memo-direct")}
assert sum(read(replays["grid-replay"]).values()) == 162
assert sum(read(replays["knn-replay"]).values()) == 336
assert sum(row["after"]["cases"] for row in read(replays["memo-direct"]).values()) == 64
changed = {case for case, row in read(Path(stem + "-probe-objects/results.json")).items()
           if row["changed"]}
assert changed == {key.rsplit("/", 1)[0] for key in layouts}
assert set(read(proof / "emitted.json")) == changed
aligned = read(Path(stem + "-aligned-arithmetic/results.json"))
for lane in ("whole", "entry"):
    assert all(row["candidate"]["ci95"][1] < 1 for row in data[lane]["cases"].values()
               if row["baseline"]["ci95"][1] < 1)
    for case in changed:
        fixed = read(Path(stem + "-placement-" + case.replace("/", "-") + "/results.json"))
        rows = [*fixed[lane]["placement"].values(), aligned["cases"][lane + "/" + case]]
        assert all(row["candidate"]["ci95"][1] < 1 for row in rows
                   if row["baseline"]["ci95"][1] < 1)

reason = (
    "All four preplanned layouts support complete-call improvements on small "
    "MD Grid and small and stock MD KNN. The changed paths retain their "
    "existing complete-call and compiled-entry confidence bounds wherever "
    "the fresh baseline had them. Every pooled compiled-entry interval "
    "includes zero. Small MD Grid's entry estimate is 2.44% slower with a "
    "95% interval from 8.22% slower to 2.47% faster."
)
with Path(stem+"-selection.json").open("x") as out:
    json.dump(dict(baseline=data["baseline"], candidate=data["candidate"],
                   frozen_before_holdout=True,
                   optimization_result_sha256=digest(primary),
                   qualification_sha256=digest(qualification),
                   emitted_sha256=digest(proof/"emitted.json"),
                   timed_sha256=digest(proof/"timed.json"),
                   all_layouts_sha256=digest(layouts_file),
                   recovery_sha256={style:digest(path) for style,path in replays.items()},
                   reason=reason), out, indent=2)
    out.write("\n")
print(reason, flush=True)
