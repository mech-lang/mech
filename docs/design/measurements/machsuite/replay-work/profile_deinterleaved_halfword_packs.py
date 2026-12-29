"""Sample Stencil 2D from the timed compiler objects at both fixed periods."""
from pathlib import Path
import sys

import profile_integer_windows as profile
from recover_workers import read, write

stem = sys.argv[1]
size = sys.argv[2] if len(sys.argv) > 2 else "stock"
assert size in ("small", "stock", "large")
case = "stencil2d/" + size
facts = read(Path(stem + "-proof/emitted.json"))[case]
row = profile.sample((case, profile.build(case)))
assert row["meta"]["sha"] == facts["objects"]["B"]
packed = facts["candidate"]
loop = facts["arithmetic"]["B"]
shares = {}
for period in (173, 277):
    samples = row["results"]["mech-" + str(period)]["leaf_samples"]
    count = sum(samples.values())
    fractions = {}
    for phase, region in (("packing", packed), ("arithmetic", loop)):
        reached = sum(n for pc, n in samples.items() if region["first"] <= pc <= region["last"])
        fractions[phase] = reached / count
    assert fractions["packing"] > 0 and fractions["arithmetic"] > 0
    shares[period] = dict(leaf=count, **fractions)
    print(period, count, {phase: round(100 * share, 2) for phase, share in fractions.items()})
receipt = profile.out / "results.json"
known = read(receipt) if receipt.is_file() else {}
known[case] = row
write(receipt, known)
write(profile.out / (size + "-executed-shares.json"), shares)
