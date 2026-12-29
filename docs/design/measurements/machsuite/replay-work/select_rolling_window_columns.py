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
cases = {f"stencil2d/{size}" for size in ("small", "stock", "large")}
assert set(layouts) == {f"{case}/{lane}" for case in cases for lane in ("whole", "entry")}
assert any(row["ci95"][0] > 1 for row in layouts.values())
assert all(row["ci95"][1] > 1 for row in layouts.values())
assert len(read(qualification)) == 30
assert all(row["candidate"]["loads"] == 5 and not row["candidate"]["stack"]
           for row in read(proof / "emitted.json").values())
assert sum(read(replay).values()) == 1544
assert sum(q["checks"] for q in read(direct).values()) == 1008
assert "631 passed; 0 failed;" in Path(stem + "-tests.log").read_text()
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 3
assert {case for case, row in read(Path(stem+"-probe-objects/results.json")).items()
        if row["changed"]} == cases
assert set(read(proof/"emitted.json")) == cases
aligned = read(Path(stem + "-aligned-arithmetic/results.json"))
reason = (
    "The matched optimization measurements support rolling packed columns. "
    "The reached continuing groups keep all widening products and remove "
    "ten packed vector loads per 24 outputs."
)
with Path(stem+"-selection.json").open("x") as out:
    json.dump(dict(baseline=data["baseline"], candidate=data["candidate"],
                   frozen_before_holdout=True,
                   optimization_result_sha256=digest(primary),
                   qualification_sha256=digest(qualification),
                   emitted_sha256=digest(proof/"emitted.json"), timed_sha256=digest(proof/"timed.json"),
                   all_layouts_sha256=digest(layout_file), recovery_sha256=digest(replay),
                   direct_checks_sha256=digest(direct), reason=reason), out, indent=2)
    out.write("\n")
print(reason, flush=True)
