"""Exercise the guarded prefix and the last unpaired sparse row."""
from concurrent.futures import ThreadPoolExecutor
from itertools import product
from pathlib import Path
import sys

import verify_sparse_stream_addresses as replay
from recover_workers import write

replay.prev, replay.new, replay.out = (Path(p).resolve() for p in sys.argv[1:])
source = replay.WORKER
kinds = "for k in 16..=32 {tests.push((k,0));}"
assert source.count(kinds) == 1
source = source.replace(kinds, "for k in 16..=44 {tests.push((k,0));}")
arm = "            32=>bindings.input[MATRICES[0].0]=bindings.input[MATRICES[1].0],"
assert source.count(arm) == 1
source = source.replace(arm, arm + """
            33..=40=>{
                let stops = &mut bindings.arrays[2];
                stops[..3].copy_from_slice(&[0,4,10]);
                stops[3..].fill(10);
                let slot = [0,4,1,5][(kind - 33) / 2];
                bindings.arrays[1][slot] = if kind % 2 == 0 {u64::MAX} else {n as u64};
            },
            41..=44=>{
                let stops = &mut bindings.arrays[2];
                let mut next = 0;
                stops[0] = 0;
                for row in 0..n {
                    // An even row count consumes one empty row before
                    // forming pairs. Every case reaches the last single row.
                    let width = if row + 1 == n {
                        [0,1,3,3][kind-41]
                    } else if row == 0 && n % 2 == 0 {
                        0
                    } else {
                        2
                    };
                    next += width;
                    stops[row+1] = next as u64;
                }
                assert!(next <= size);
                if kind == 44 {
                    bindings.arrays[1][next-1] = u64::MAX;
                }
            },""")
replay.WORKER = source
with ThreadPoolExecutor(max_workers=3) as pool:
    records = dict(pool.map(replay.audit, product(
        ("ellpack", "spmv"), ("small", "stock", "large"), ("original", "decoded"))))
assert len(records) == 12
assert sum(row["cases"] for row in records.values()) == 774
write(replay.out / "results.json", records)
print("774 linked comparisons verified.", flush=True)
