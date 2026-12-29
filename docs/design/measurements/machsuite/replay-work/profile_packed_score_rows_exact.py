"""Sample reached score loops with verified words at the measured entry address."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from statistics import median
import json
import re
import sys

from profile_backprop_regression import link, profile
from recover_workers import read, write
from check_sparse_placement import entry_address


stem = sys.argv[1]
out = Path(stem + "-exact-profile")
plan_path = Path(stem + "-matched")
plans = read(plan_path / "plan.json")
observations = [json.loads(line) for line in (plan_path / "observations.jsonl").read_text().splitlines()]
proof = read(Path(stem + "-proof/attribution.json"))
sizes = ("small", "stock", "large")
jobs = {(size, role): plans["actors"]["entry"][f"nw/{size}"][role] for size in sizes for role in "AB"}
with ThreadPoolExecutor(max_workers=3) as pool:
    assemblers = dict(zip(jobs, pool.map(lambda key: link(jobs[key], out.joinpath(*key)), jobs)))
findings = {}
for size in sizes:
    for role, period in (("A", 173), ("B", 173), ("B", 277), ("A", 277)):
        scope = f"nw/{size}"
        where = out / size / role
        actor = jobs[size, role]
        loops = {name: bounds for name, bounds in proof[scope][role].items() if name in ("scalar", "packed")}
        raw = re.findall(r"(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+", (where / "mech-entry.asm").read_text())
        assert int(raw[0][0], 16) == actor["entry_address"] == entry_address(where / "mech-entry")
        words = {int(a, 16) - actor["entry_address"]: w for a, w in raw}
        for loop in loops.values():
            assert [words[pc] for pc in range(loop["head"], loop["latch"]+4, 4)] == loop["words"]
        repeats = max(500, round(750e6 / median(o["time_ns"][role] for o in observations if o["case"] == scope and o["lane"] == "entry")))
        receipt = profile(actor, where, assemblers[size, role], repeats, period)
        touched = Counter()
        total = 0
        for line in (where / f"samples-{period}.txt").read_text().splitlines():
            if not line.startswith("1 "):
                continue
            _, count, offset, _, label = line.split(" ", 4)
            count, offset = int(count), int(offset)
            total += count
            for name, loop in loops.items():
                if loop["head"] <= offset <= loop["latch"]:
                    touched[name] += count
                    op, args = assemblers[size, role][0][offset]
                    if op in ("mov.s", "sxtw") or (op.startswith("dup") and ", w" in args):
                        touched["scalar transfers in " + name] += count
        assert total == sum(receipt["symbols"].values()) and total
        receipt.update(loop_samples=dict(touched), total=total, entry=actor["entry_address"])
        findings[f"{size}/{role}/{period}"] = receipt
        print(size, role, period, {name: round(n / total, 4) for name, n in touched.items()},
              "hot", [(entry["op"], entry["operands"], round(entry["count"] / total, 4)) for entry in receipt["hot"][:4]], flush=True)
write(out / "results.json", findings)
