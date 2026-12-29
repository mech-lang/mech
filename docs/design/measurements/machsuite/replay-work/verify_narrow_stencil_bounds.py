"""Verify both sides of the inclusive signed halfword sum bound."""
from pathlib import Path
import sys

from audit_narrow_stencil_sums import HalfwordTrace
from audit_paired_stencil_edges import GEOMETRY, expected_result, inputs
from recover_workers import digest, read, write

[stem] = sys.argv[1:]
folder = Path(stem + "-proof")
objects = read(folder / "emitted.json")
report = {}
for case in objects:
    size = case.split("/")[1]
    before, after = [(folder / f"stencil3d-{size}-{role}.asm").read_text() for role in "AB"]
    values, coeffs = inputs(case)
    for magnitude in (-5462, -5461, 0, 5461, 5462):
        # Fill all six neighboring cells with the same value. Their sum
        # reaches the full bound, including the negative extremum.
        changed = [magnitude] * len(values)
        expected, boundary = expected_result(changed, coeffs, GEOMETRY[size])
        paths = {}
        for role, asm in zip("AB", (before, after)):
            trace = HalfwordTrace(asm, changed, coeffs)
            counts = trace.run()
            assert trace.regions["output"][1] == expected and trace.copy_read == boundary
            assert len(trace.result_writes) == len(values)
            paths[role] = counts
        narrow = abs(magnitude) <= 5461
        assert bool(paths["B"]["ops"]["add.8h"]) == narrow
        assert bool(paths["B"]["ops"]["mla.4s"]) != narrow
        print(case, magnitude, "halfword" if narrow else "original word lanes", flush=True)
        report[f"{case}/{magnitude}"] = {
            "narrow": narrow,
            "baseline_instructions": paths["A"]["instructions"],
            "candidate_instructions": paths["B"]["instructions"],
            "candidate_packed_bytes": paths["B"]["packed_write_bytes"],
        }
write(folder / "signed-bounds.json", report)
