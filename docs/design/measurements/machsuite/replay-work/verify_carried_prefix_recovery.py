"""Compare linked error origins with malformed current and following raw keys."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import sys

import verify_gather_prefix as probe
from recover_workers import ROOT, write

parent, candidate, output = sys.argv[1:]
probe.prev, probe.new, probe.out = (ROOT / name for name in (parent, candidate, output))
before = "    for (kind,index) in tests {"
after = """    if !table {
        let width = size / n;
        for row in [1, 2, n / 2, n - 1] {
            let at = row * width;
            tests.push((33, at));
            tests.push((34, at));
            tests.push((35, at + 1));
        }
    }
    for (kind,index) in tests {"""
assert probe.WORKER.count(before) == 1
probe.WORKER = probe.WORKER.replace(before, after)
before = "            _=>unreachable!(),"
after = """            33=>bindings.arrays[1][index]=u64::MAX,
            34=>{
                // The prior row reaches an out-of-range index before
                // the following row would overflow its index expression.
                bindings.arrays[1][index-1]=n as u64;
                bindings.arrays[1][index]=u64::MAX;
            },
            35=>bindings.arrays[1][index]=n as u64,
            _=>unreachable!(),"""
assert probe.WORKER.count(before) == 1
probe.WORKER = probe.WORKER.replace(before, after)
variants = [(name, size, form) for name in ("ellpack", "spmv")
            for size in ("small", "stock", "large") for form in ("original", "decoded")]
with ThreadPoolExecutor(max_workers=3) as pool:
    report = dict(pool.map(probe.audit, variants))
write(probe.out / "results.json", report)
print(sum(row["cases"] for row in report.values()), "linked cases verified", flush=True)
