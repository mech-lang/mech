"""Exercise both full row lanes, singleton tails, exact replay and narrow spans."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from itertools import product
import sys

from recover_workers import digest, write

source = Path("shared-gather-prefix-direct.py")
isolated = {"__name__": "shared_fixtures"}
exec(compile(source.read_text(), str(source), "exec"), isolated)
build = isolated["build"]
stem, parent = sys.argv[1:3]
before, after = [Path(name + "-compiler/candidate-driver").resolve()
                 for name in (parent, stem)]
out = Path(stem + "-typed-direct").resolve()
layouts = {(width, slots, False) for width in range(7,18) for slots in (4,37)}
for width in (8,10,12,14,16):
    layouts.add((width, 16_384 - 33 * (2 * width + 1) + 1, False))
    layouts.add((width, 37, True))

def test(job):
    (width, values, negative), form = job
    key = (f"{width}x{values}{'-negzero' if negative else ''}/{form}")
    folder = out / key
    a, sha_a = build(before, folder / "before", form, width, values, negative)
    b, sha_b = build(after, folder / "after", form, width, values, negative)
    assert len(a.splitlines()) == (width + 1) * width * 18
    assert a == b, key
    changed = 8 <= width <= 16 and width % 2 == 0
    assert (sha_a != sha_b) == changed, (key, sha_a, sha_b)
    print(key, len(a.splitlines()), changed, flush=True)
    return key, dict(cases=len(a.splitlines()), changed=changed, before=sha_a, after=sha_b,
                     verified_output_sha256=digest(folder / "after/probe.stdout"))

with ThreadPoolExecutor(max_workers=3) as pool:
    results = dict(pool.map(test, product(sorted(layouts), ("original", "decoded"))))
write(out / "results.json", results)
print(sum(record["cases"] for record in results.values()), "verified direct cases", flush=True)
