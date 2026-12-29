"""Profile the exact pairs from the weight-update address comparison."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import sys

from audit_packed_column_bias import update_loop
from check_sparse_placement import entry_address
from profile_backprop_regression import link, profile
from recover_workers import digest, read, write

stem = sys.argv[1]
root = Path(stem + "-workspace-mode-profile").resolve()
pairs = read(Path(stem + "-hot-update/plan.json"))["actors"]
proof = read(Path(stem + "-proof/emitted.json"))
repeats = {"small": 4400, "stock": 1200, "large": 650}
targets = {}
for size in repeats:
    case = "backprop/" + size
    for role in "AB":
        actor = pairs["entry/" + case][role].copy()
        actor["object_sha256"] = proof[case]["text"][role]["object_sha256"]
        targets[size, role] = actor


def emit(key):
    actor = targets[key]
    size, role = key
    out = root.joinpath(*key)
    assembly = link(actor, out)
    binary = out / "mech-entry"
    case = "backprop/" + size
    leaf = update_loop(binary, proof[case]["update_loops"][role]["symbol"])
    assert leaf["words"] == proof[case]["update_loops"][role]["words"]
    assert leaf["address"] == update_loop(Path(actor["path"], actor["binary"]), leaf["symbol"])["address"]
    return key, assembly


with ThreadPoolExecutor(max_workers=3) as pool:
    assembly = dict(pool.map(emit, targets))
results = {}
for size, count in repeats.items():
    for role, period in (("A",173), ("B",173), ("B",277), ("A",277)):
        key = size, role
        folder = root.joinpath(*key)
        result = profile(targets[key], folder, assembly[key], count, period)
        result["profile_binary_sha256"] = digest(folder / "mech-entry")
        result["entry_address"] = entry_address(folder / "mech-entry")
        result["timed_binary_sha256"] = targets[key]["binary_sha256"]
        results[f"{size}/{role}/{period}"] = result
        total = sum(result["symbols"].values())
        print(size, role, period, round(100 * result["stack_samples"] / total, 2), "% root stack traffic",
              result["symbols"].most_common(4), flush=True)
write(root / "results.json", results)
