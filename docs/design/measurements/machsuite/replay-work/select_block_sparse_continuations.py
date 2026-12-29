"""Freeze the bounded SIMD continuation experiment before holdout qualification."""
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
cases = {f"ellpack/{size}" for size in ("small", "stock")}
assert set(layouts) == {f"{case}/{lane}" for case in cases for lane in ("whole", "entry")}
assert all(layouts[k]["ci95"][0]>1 for k in ("ellpack/small/entry","ellpack/small/whole","ellpack/stock/whole"))
assert layouts["ellpack/stock/entry"]["ci95"][0]<1<layouts["ellpack/stock/entry"]["ci95"][1]
assert len(read(qualification)) == 30
assert len(read(proof/"alignment.json"))==4
assert len(read(proof/"timed.json")["primary"])==4
assert all(row["B"]["counts"]["branches"]<row["A"]["counts"]["branches"] and
           row["B"]["counts"]["ops"]["mov.d"]<row["A"]["counts"]["ops"]["mov.d"]
           for row in read(proof / "emitted.json").values())
assert sum(q["cases"] for q in read(replay).values()) == 1428
assert sum(q["cases"] for q in read(direct).values()) == 58624
assert "631 passed; 0 failed;" in Path(stem + "-tests.log").read_text()
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 4
assert {case for case, row in read(Path(stem+"-probe-objects/results.json")).items()
        if row["changed"]} == cases
assert set(read(proof/"emitted.json")) == cases
aligned = read(Path(stem + "-aligned-arithmetic/results.json"))
reason = (
    "Both changed complete calls and small compiled entry improve with all four planned "
    "layouts equally weighted. Stock entry is inconclusive with losses in the primary "
    "and indexed-load-matched layouts, a gain at 0x2e00 and no clear effect at 0x2e80. "
    "Keep the gains and investigate that placement-dependent regression. No change to "
    "the large streamed path or the other 27 optimization objects. No new parity crossing."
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
