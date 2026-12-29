"""Freeze the paired Stencil 3D improvement before holdout qualification."""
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
direct = Path(stem + "-direct/results.json")
data, layouts = read(primary), read(layout_file)
cases = {f"stencil3d/{size}" for size in ("small",)}
assert set(layouts) == {f"{case}/{lane}" for case in cases for lane in ("whole", "entry")}
prior=read(Path("paired-window-rows-all-layouts.json"))
assert all(prior[key]["ci95"][1] < 1 for key in layouts)
assert read(Path(stem+'-probe-objects/results.json'))["stencil3d/small"]["sha256"]==read(Path("carried-window-rows-probe-objects/results.json"))["stencil3d/small"]["sha256"]
assert len(read(proof/"alignment.json"))==2
assert len(read(qualification))==30
assert all(row["counts"]["B"]["row_iterations"] == 2*row["counts"]["A"]["row_iterations"]
           for row in read(proof / "emitted.json").values())
assert sum(read(replay).values())==1832
assert sum(row["checks"] for row in read(direct).values())==1008
assert "631 passed; 0 failed;" in Path(stem + "-tests.log").read_text()
assert Path(stem + "-proof-test.log").read_text().count("1 passed; 0 failed;") == 1 + Path(Path(stem+"-parent").read_text().strip()+"-proof-test.log").read_text().count("1 passed; 0 failed;")
assert {case for case, row in read(Path(stem+"-probe-objects/results.json")).items()
        if row["changed"]} == cases
assert set(read(proof/"emitted.json")) == cases
improved = sorted(k for k,v in layouts.items() if v["ci95"][0]>1)
regressed = sorted(k for k,v in layouts.items() if v["ci95"][1]<1)
assert improved or not regressed
reason = ("Restore the single-vector object with the previously established advantage. Supported improvements in this new comparison include " + (", ".join(improved) or "none") +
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
