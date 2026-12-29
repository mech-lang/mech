"""Preserve exact results, errors and allocation facts in each window output layout."""
from concurrent.futures import ThreadPoolExecutor
from itertools import product
from pathlib import Path
import sys

from recover_workers import write
from verify_widening_replay import probe


def verify(previous, trial, out):
    def compare(task):
        case = Path(*task)
        target = out / case
        a = probe(previous / case, target / "A")
        b = probe(trial / case, target / "B")
        assert a == b, case
        outcomes = [line for line in b.splitlines() if line.startswith("case ")]
        assert outcomes
        print(case, len(outcomes), "exact calls", flush=True)
        return str(case), len(outcomes)

    with ThreadPoolExecutor(max_workers=3) as pool:
        results = dict(pool.map(compare, product(("stencil2d","stencil3d"),
                         ("small","stock","large"), ("original","decoded"))))
    write(out / "results.json", results)


if __name__ == "__main__":
    verify(*(Path(arg).resolve() for arg in sys.argv[1:]))
