"""Sample the original and trial code with a verified copy of each timed numerical leaf."""
from copy import deepcopy
from pathlib import Path
import sys

from attribute_window import decode
import profile_integer_windows as profile
from recover_workers import read, write

stem, previous = sys.argv[1:]
case = "stencil2d/stock"
plan, observations = profile.plan, profile.observations
folder = Path(stem + "-proof")
facts = read(folder / "emitted.json")[case]
trace = read(folder / "pack-trace.json")[case]
results = {}
for role in "AB":
    profile.stem = previous if role == "A" else stem
    profile.plan = deepcopy(plan)
    for lane in ("entry", "whole"):
        profile.plan["actors"][lane][case]["B"] = plan["actors"][lane][case][role]
    profile.observations = [
        dict(row, time_ns=dict(row["time_ns"], B=row["time_ns"][role])) for row in observations]
    profile.out = Path(stem + "-window-profile-" + role)
    row = profile.sample((case, profile.build(case)))
    assert row["meta"]["sha"] == facts["objects"][role]
    write(profile.out / "results.json", row)
    code = decode((folder / ("stencil2d-stock-" + role + ".asm")).read_text())
    packed = set(trace[role]["pcs"])
    for period in (173, 277):
        raw = row["results"][f"mech-{period}"]["leaf_samples"]
        total = sum(raw.values())
        reached = {pc: count for pc, count in raw.items() if pc in packed}
        assert reached
        def count_ops(prefix):
            return sum(n for pc, n in reached.items() if code[pc][0].startswith(prefix))
        result = dict(pack_samples=sum(reached.values()), total=total, paired_load=count_ops("ldp"),
                      structure_load=count_ops("ld4"), paired_store=count_ops("stp"),
                      narrowing=count_ops("sqxtn"), transfer=count_ops("mov.d"),
                      unpack=count_ops("uzp1"), union=count_ops("orr"),
                      arithmetic=sum(count for pc, count in row["results"][f"mech-{period}"]["leaf_samples"].items()
                                     if facts["arithmetic"][role]["first"] <= int(pc) <= facts["arithmetic"][role]["last"]))
        results[f"{role}/{period}"] = result
        print(role, period, {key: round(n * 100 / total, 1) for key, n in result.items() if key != "total"},
              flush=True)
write(folder / "stock-profile.json", results)
