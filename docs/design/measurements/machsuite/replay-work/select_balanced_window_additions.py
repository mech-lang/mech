"""Freeze the supported small complete-call gain before opening the holdout."""
from pathlib import Path
import json

from recover_workers import digest, read

stem = "balanced-window-additions"
primary = Path(stem + "-matched/results.json")
layout_path = Path(stem + "-all-layouts.json")
qualification = Path(stem + "-qualified/qualification.json")
proof = Path(stem + "-proof")
recovery = Path(stem + "-replay/results.json")
data, layouts = read(primary), read(layout_path)
sizes = ("small", "stock", "large")
changed = {"stencil3d/" + size for size in sizes}
assert len(read(qualification)) == 30
assert sum(read(recovery).values()) == 1832
assert sum(r["checks"] for r in read(Path(stem + "-direct/results.json")).values()) == 720
assert "631 passed; 0 failed;" in Path(stem + "-tests.log").read_text()
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 3
assert {case for case, row in read(Path(stem + "-probe-objects/results.json")).items()
        if row["changed"]} == changed
assert set(layouts) == {f"{case}/{lane}" for case in changed for lane in ("entry", "whole")}
winner = "stencil3d/small/whole"
assert layouts[winner]["ci95"][0] > 1
assert all(row["ci95"][0] <= 1 <= row["ci95"][1] for key, row in layouts.items() if key != winner)
aligned = read(Path(stem + "-aligned-arithmetic/results.json"))
for lane in ("whole", "entry"):
    rows = data[lane]["cases"]
    assert len(rows) == 30
    assert all(row["candidate"]["ci95"][1] < 1 for row in rows.values() if row["baseline"]["ci95"][1] < 1)
    sizes_with_parity = ("small", "stock") if lane == "whole" else ("stock",)
    for size in sizes_with_parity:
        case = "stencil3d/" + size
        alternate = read(Path(stem + "-placement-" + case.replace("/", "-") + "/results.json"))
        assert all(row["candidate"]["ci95"][1] < 1 for row in alternate[lane]["placement"].values())
        assert aligned["cases"][lane + "/" + case]["candidate"]["ci95"][1] < 1

reason = (
    "The preplanned four-layout comparison confirms a small Stencil 3D "
    "complete-call gain and preserves its parity margin. All three compiled "
    "entries and stock and large complete calls are inconclusive. Previously "
    "qualified cases retain both bounds wherever they had them in the fresh "
    "comparator. The proof preserves the original signed admission and checks "
    "every regrouped sum at that same bound."
)
with Path(stem + "-selection.json").open("x") as out:
    json.dump(dict(baseline=data["baseline"], candidate=data["candidate"], frozen_before_holdout=True,
                   optimization_result_sha256=digest(primary), qualification_sha256=digest(qualification),
                   emitted_sha256=digest(proof/"emitted.json"), timed_sha256=digest(proof/"timed.json"),
                   all_layouts_sha256=digest(layout_path), recovery_sha256=digest(recovery), reason=reason),
              out, indent=2)
    out.write("\n")
print(reason, flush=True)
