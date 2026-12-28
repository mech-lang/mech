"""Exercise typed non-tail calls independently of the benchmark programs."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import runpy
import shutil
import struct
import subprocess
import tempfile

API = runpy.run_path(str(Path(__file__).with_name("qualify-polybench-compact-call.py")))

HOST = r"""#![allow(dead_code, unused_imports)]
mod compact_runtime;
use compact_runtime::{Heap, NativeStatus, Owner, OwnerStorage, mech_compact_release_nullable};
use std::{ffi::c_void, io::Write};
unsafe extern "C" {
    fn mech_compact_closed_v2(heap:*mut c_void, input:*const u64, output:*mut u64) -> NativeStatus;
}
fn main() {
    let n = std::env::args().nth(1).unwrap().parse::<u64>().unwrap();
    let expected = std::env::args().nth(2).unwrap().parse::<u64>().unwrap();
    let data = [2.0f64, -3.0, 5.0];
    let mut inputs = [0u64; 7];
    inputs[DATA..DATA+6].copy_from_slice(&[data.as_ptr() as u64,3,3,1,3,0]);
    inputs[DEPTH] = n;
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut storage);
    let mut out = [u64::MAX; 6];
    // Both packet layouts are checked against the emitted metadata before linking.
    let status = unsafe {mech_compact_closed_v2((&mut heap as *mut Heap).cast(), inputs.as_ptr(), out.as_mut_ptr())};
    assert_eq!(data,[2.0, -3.0, 5.0]);
    assert_eq!(status.status, expected, "source site {}", status.origin);
    if expected != 0 {
        assert_eq!(out, [u64::MAX; 6]);
        eprintln!("{}",status.origin);
    } else {
        let [ptr, len, cap, r, c, owner] = out;
        assert!(ptr!=0 && len<=cap && r==1 && c==len);
        let buf=unsafe {std::slice::from_raw_parts(ptr as *const u8,len as usize * 8)};
        std::io::stdout().write_all(buf).unwrap();
        assert_eq!(unsafe {mech_compact_release_nullable(&mut heap, owner as *mut Owner)}, 0);
        // No hidden extra retain or leaked child allocation may survive a successful call.
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
}
"""

LADDER = """ladder(row<[f64]:1,_>, levels<u64>) => (out<[f64]:1,_>) :=
  out := (levels == 0u64?
    | true => row
    | false => [ladder(row, levels - 1u64), row]).
ladder(Data<[f64]:1,_>, side<u64>)
"""

TREE = """base := Data<[f64]:1,_>
branch(xs<[f64]:1,_>, n<u64>) => (ys<[f64]:1,_>) :=
  ys := (n == 0u64?
    | true => xs + base
    | false => [branch(xs + 1.0, n - 1u64), branch(xs - 2.0, n - 1u64)]).
branch(base, side<u64>)
"""


def check(driver, folder, program, cases):
    folder.mkdir()
    source, inputs = folder / "tree.mec", folder / "inputs.json"
    source.write_text(program)
    inputs.write_text(json.dumps(dict(Data=dict(shape=[1, 3], values=[2., -3., 5.]), side=dict(u64=3))))
    hashes = []
    for mode in ("emit-compact", "emit-compact-decoded"):
        obj = folder / (mode + ".o")
        env = {k: v for k, v in os.environ.items() if not k.startswith("MECH_")}
        out = json.loads(subprocess.check_output([driver, source, inputs, "0", f"{mode}={obj}"], env=env))
        assert out["status"] == "ok", out
        meta = json.loads(Path(out["metadata"]).read_text())
        frame, = meta["recursive_frames"]
        assert frame["stack_bytes"] > 0 and frame["code_bytes"] > 0
        assert frame["depth"] == 24 and frame["stack_bytes"] * frame["depth"] <= meta["stack_bytes"]
        assert meta["input_words"] == 7 and meta["output_words"] == 6
        matrix, depth = sorted(meta["inputs"], key=lambda p: -p["type"]["words"])
        assert matrix["type"]["words"] == 6 and depth["type"]["words"] == 1
        assert matrix["type"]["kind"]["array_element"]["kind"]["float"]
        assert meta["output_types"][0]["kind"]["array_element"]["kind"]["float"]
        digest = hashlib.sha256(obj.read_bytes()).hexdigest()
        assert digest == meta["object_sha256"]
        hashes.append(digest)
    assert hashes[0] == hashes[1]
    host = HOST.replace("DATA", str(matrix["input_offset"])).replace("DEPTH", str(depth["input_offset"]))
    (folder / "main.rs").write_text(host)
    shutil.copytree(API["RUNTIME"], folder / "compact_runtime")
    cmd = ["rustc", "--edition=2024", "-C", "opt-level=2", "-C", "panic=abort",
           "-C", f"link-arg={obj}", "main.rs", "-o", "worker"]
    subprocess.run(API["compact_runtime_link"](cmd, obj), cwd=folder, check=True)
    origins = set()
    for n, status, values in cases:
        result = subprocess.run([folder / "worker", str(n), str(status)], capture_output=True)
        assert result.returncode == 0, (n, result.stderr)
        assert result.stdout == struct.pack(f"<{len(values)}d", *values), n
        if status:
            assert 0 <= int(result.stderr) < meta["source_blocks"]
            origins.add(int(result.stderr))
    assert len(origins) <= 1, origins


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("driver", type=Path)
    driver = parser.parse_args().driver.resolve()
    base = [2., -3., 5.]

    def tree(n, v=0):
        return tree(n-1, v+1) + tree(n-1, v-2) if n else [2*x+v for x in base]

    with tempfile.TemporaryDirectory() as path:
        tmp = Path(path)
        check(driver, tmp / "ladder", LADDER,
              [(n, 0, base*(n+1)) for n in (0, 1, 7, 24)] + [(25, 2, [])])
        # A read failing in a child must identify the same site as a root failure.
        invalid = LADDER.replace("true => row", "true => [row[99u64] | i <- 1u64..=3u64, i > 0u64]")
        check(driver, tmp / "bounds", invalid, [(n, 0x19401, []) for n in (0, 1, 5)])
        check(driver, tmp / "tree", TREE, [(n, 0, tree(n)) for n in (0, 1, 4, 8)])


if __name__ == "__main__":
    main()
