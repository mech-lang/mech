"""Freeze the optimization choice before opening the holdout."""
import json
from pathlib import Path

from recover_workers import digest, read

stem = "narrow-stencil-sums"
primary = Path(stem + "-matched/results.json")
proof = Path(stem + "-proof")
data = read(primary)
layouts_path = Path(stem + "-all-layouts.json")
layouts = read(layouts_path)
assert set(layouts) == {f"stencil3d/{size}/{lane}" for size in ("stock", "large") for lane in ("whole", "entry")}
assert all(row["ci95"][0] > 1 for row in layouts.values()), layouts
assert len(read(proof / "timed.json")["primary"]) == 4
assert len(read(proof / "timed.json")["alternate"]) == 8
changed = read(Path(stem + "-probe-objects/results.json"))
assert {case for case, result in changed.items() if result["changed"]} == {"stencil3d/stock", "stencil3d/large"}
for lane in ("whole", "entry"):
    rows = data[lane]["cases"]
    assert len(rows) == 30
    assert all(row["candidate"]["ci95"][1] < 1
               for row in rows.values() if row["baseline"]["ci95"][1] < 1)
    alternative = read(Path(stem + "-placement-stencil3d-stock/results.json"))
    assert all(row["candidate"]["ci95"][1] < 1 for row in alternative[lane]["placement"].values())
    aligned = read(Path(stem + "-aligned-arithmetic/results.json"))
    assert aligned["cases"][lane + "/stencil3d/stock"]["candidate"]["ci95"][1] < 1

reason = (
    "Retain the halfword sum lowering. Every stock and large Stencil 3D "
    "speedup interval is positive across four matched layouts. Stock "
    "remains below both strict C bounds in every layout. The original "
    "scratch allocation and checked word arithmetic remain available "
    "after narrow range failure. All other optimization objects are identical."
)
receipt = {
    "baseline": data["baseline"],
    "candidate": data["candidate"],
    "optimization_result_sha256": digest(primary),
    "frozen_before_holdout": True,
    "qualification_sha256": digest(Path(stem + "-qualified/qualification.json")),
    "emitted_sha256": digest(proof / "emitted.json"),
    "timed_sha256": digest(proof / "timed.json"),
    "all_layouts_sha256": digest(layouts_path),
    "recovery_sha256": digest(Path(stem + "-full-replay/results.json")),
    "reason": reason,
}
with Path(stem + "-selection.json").open("x") as f:
    json.dump(receipt, f, indent=2)
    f.write("\n")
print(reason, flush=True)
