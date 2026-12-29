"""Compare raw ordered results and recovery with the published compiler."""
from concurrent.futures import ThreadPoolExecutor
from importlib.util import module_from_spec, spec_from_file_location
from itertools import product
from pathlib import Path
import sys

from recover_workers import digest, write

spec = spec_from_file_location("padding_probe", Path("streamed-padding-keys-direct.py"))
probe = module_from_spec(spec)
spec.loader.exec_module(probe)
probe.source = probe.source.replace(":Step(first, 0.0)", ":Step(first, -0.0)")
probe.runner = probe.runner.replace(".fold(0.0f64,", ".fold(-0.0f64,")


def compare(case):
    (width, values), form = case
    folder = root / f"{width}x{values}" / form
    a, before = probe.build(parent, folder / "before", form, width, values)
    b, after = probe.build(candidate, folder / "after", form, width, values)
    tests = (width + 1) * width * 16
    assert len(a.splitlines()) == tests
    assert len(b.splitlines()) == tests
    assert a == b, next((row for row in zip(a.splitlines(), b.splitlines()) if row[0] != row[1]), "")
    print(width, values, form, tests, before != after, flush=True)
    return f"{width}x{values}/{form}", dict(cases=tests, before=before, after=after,
                                          output=digest(folder / "after/probe.stdout"))


if __name__ == "__main__":
    parent, candidate, root = [Path(arg).resolve() for arg in sys.argv[1:]]
    shapes = [(width, 37) for width in (7, 8, 9, 10, 11, 12, 13, 16, 17)]
    shapes += [(width, 16_384) for width in (7, 8, 9, 10, 11, 12, 13)]
    with ThreadPoolExecutor(max_workers=3) as pool:
        results = dict(pool.map(compare, product(shapes, ("original", "decoded"))))
    write(root / "results.json", results)
    print(sum(row["cases"] for row in results.values()), "raw output and recovery checks", flush=True)
