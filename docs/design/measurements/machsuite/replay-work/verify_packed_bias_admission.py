"""Compare allocation failures in the first complete Backprop step."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import sys

from recover_workers import write
import verify_backprop_cached_publication as recovery

parent, trial, destination = sys.argv[1:]
out = Path(destination).resolve()
old = "for deny in [1, 2, 9, 32, 64, count / 2, count - 1, count] {"
assert recovery.PROBE.count(old) == 1
recovery.PROBE = recovery.PROBE.replace(old, "for deny in 1..=36 {")


def check(case):
    size, form = case
    folders = [Path(stem + "-qualified", "backprop", size, form).resolve()
               for stem in (parent, trial)]
    a, b = [recovery.replay(folder, out / size / form / role)
            for folder, role in zip(folders, "AB", strict=True)]
    assert a == b, case
    receipts = {}
    for name, stdout in zip(("automatic", "workspace"), a, strict=True):
        rows = [line.split() for line in stdout.splitlines() if line.startswith("deny ")]
        assert [int(row[1]) for row in rows] == list(range(1, 37))
        receipts[name] = [dict(allocation=int(row[1]), status=int(row[2]), origin=int(row[3]))
                          for row in rows]
    print(size, form, "72 allocation denial and retry comparisons", flush=True)
    return "/".join(case), receipts


with ThreadPoolExecutor(max_workers=3) as pool:
    write(out / "results.json", dict(pool.map(check, [
        (size, form) for size in ("small", "stock", "large") for form in ("original", "decoded")
    ])))
