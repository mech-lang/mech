"""Check every cell of a different periodic expression, plus ineligible programs."""
import argparse
import json
import os
from pathlib import Path
import random
import runpy
import shutil
import struct
import subprocess
import sys
import tempfile

API = runpy.run_path(str(Path(__file__).with_name("qualify-polybench-compact-call.py")))
SOURCE = """difference(signal<[f64]:1,_>, width<u64>, pitch<u64>, t<u64>) => (d<f64>) :=
  digit := (t / pitch) % width
  origin := t + 1u64 - digit * pitch
  d := signal[origin + pitch * ((1u64 + digit) % width)] - signal[origin + ((digit + width - 1u64) % width) * pitch].
transform(signal<[f64]:1,_>, width<u64>, pitch<u64>) => <[f64]:1,_> :=
  [difference(signal, width, pitch, t) | t <- 0u64..(width * width * width)].

input := Data<[f64]:1,_>
samples := input * 2.0
width := side<u64>
a := transform(samples, width, 1u64)
b := transform(a, width, width)
c := transform(a, width, width * width)
a * 0.5 - b + c
"""

HOST = """#![allow(dead_code, unused_imports)]
mod compact_runtime;
use compact_runtime::{Heap, NativeStatus, OwnerStorage};
use std::{ffi::c_void, io::{Read, Write}};
unsafe extern "C" {
    fn mech_compact_closed_v2(heap:*mut c_void,input:*const u64,output:*mut u64)->NativeStatus;
}
fn main() {
    let args=std::env::args().collect::<Vec<_>>();
    let n=args[1].parse::<u64>().unwrap();
    let mut bytes=Vec::new();
    std::io::stdin().read_to_end(&mut bytes).unwrap();
    let data=bytes.chunks_exact(8).map(|v|u64::from_le_bytes(v.try_into().unwrap())).collect::<Vec<_>>();
    let len=data.len() as u64;
    let mut input=[0u64;7];
    let start=DATA_PORT;
    input[start..start+6].copy_from_slice(&[data.as_ptr() as u64,len,len,1,len,0]);
    input[SIDE_PORT]=n;
    let mut out=[0u64;6];
    let mut storage=OwnerStorage::default();
    let mut heap=Heap::with_owner_storage(&mut storage);
    let status=unsafe {mech_compact_closed_v2((&mut heap as *mut Heap).cast(),input.as_ptr(),out.as_mut_ptr())};
    assert!(data.iter().flat_map(|x|x.to_le_bytes()).eq(bytes.iter().copied()));
    eprintln!("peak {}",heap.counters.peak_payload_bytes);
    if args.len()==3 {
        assert_ne!(status.status,0);
        assert_eq!(out,[0;6]);
        if args[2]=="overflow" {assert_eq!(status.status,1);}
    } else {
        assert_eq!(status.status,0,"origin {}",status.origin);
        let [ptr,k,cap,r,c,_]=out;
        assert!(ptr!=0 && k<=cap && k==len && r==1 && c==len);
        let buffer=unsafe {std::slice::from_raw_parts(ptr as *const u8,k as usize * 8)};
        std::io::stdout().write_all(buffer).unwrap();
    }
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes,0);
}
"""


def build(driver, tmp, source, eligible, metal=False):
    env = {k: v for k, v in os.environ.items() if not k.startswith("MECH_")}
    if metal:
        env["MECH_COMPACT_METAL_GRIDS"] = "1"
    src, cfg = tmp / "spec.mec", tmp / "input.json"
    src.write_text(source)
    cfg.write_text(json.dumps(dict(Data=dict(shape=[1, 64], values=[1.]*64), side=dict(u64=4))))
    hashes = []
    for mode in ("emit-compact", "emit-compact-decoded"):
        obj = tmp / (mode + ".o")
        out = json.loads(subprocess.check_output([driver, src, cfg, "0", f"{mode}={obj}"], env=env))
        assert out["status"] == "ok", out
        meta = json.loads(Path(out["metadata"]).read_text())
        plans = [m["grid_fusion"] for m in meta.get("range_run_maps", []) if "grid_fusion" in m]
        assert bool(plans) == eligible, plans
        if eligible:
            assert all(p["metal"] == metal for p in plans), plans
            assert metal or any(p["saved_vector_ops"] for p in plans), plans
            assert metal or any((p.get("reuse") or {}).get("planes") == 4 for p in plans), plans
            assert any(0 < p["required_checks"] < p["checked_nodes"] for p in plans), plans
        hashes.append(obj.read_bytes())
    assert hashes[0] == hashes[1]
    if not eligible:
        return
    matrix, side = sorted(meta["inputs"], key=lambda port: -port["type"]["words"])
    assert meta["input_words"] == 7 and meta["output_words"] == 6
    assert matrix["type"]["words"] == 6 and side["type"]["words"] == 1
    assert matrix["type"]["kind"]["array_element"]["kind"]["float"]
    host = HOST.replace("DATA_PORT", str(matrix["input_offset"])).replace("SIDE_PORT", str(side["input_offset"]))
    (tmp / "main.rs").write_text(host)
    shutil.copytree(API["RUNTIME"], tmp / "compact_runtime")
    cmd = ["rustc", "--edition=2024", "-C", "opt-level=2", "-C", "panic=abort",
           "-C", f"link-arg={obj}", "main.rs", "-o", "worker"]
    if metal:
        bridge = Path(__file__).resolve().parents[1] / "hosts/gpu/src/array_aot/metal/MetalGrid.swift"
        lib = tmp / "libgrid.dylib"
        subprocess.run(["swiftc", "-emit-library", bridge, "-o", lib], check=True)
        cmd += ["-C", f"link-arg={lib}"]
    subprocess.run(API["compact_runtime_link"](cmd, obj), cwd=tmp, check=True)


def compare(worker, n, metal=False):
    rng = random.Random(n)
    data = [rng.uniform(-10, 10) for _ in range(n**3)]
    fmt = f"<{len(data)}d"

    def difference(xs, stride):
        def at(i, step):
            lane = i//stride % n
            return xs[i + ((lane+step) % n - lane)*stride]
        return [at(i, 1) - at(i, -1) for i in range(n**3)]

    def expected(xs):
        a = difference([2*x for x in xs], 1)
        return struct.pack(fmt, *(0.5*x - y + z for x, y, z in
                                  zip(a, difference(a, n), difference(a, n*n), strict=True)))

    frame = struct.pack(fmt, *data)
    def invoke(data, *extra):
        result = subprocess.run([worker, str(n), *extra], input=data, capture_output=True, check=True)
        dispatched = b"metal-grid " in result.stderr
        if not extra or extra[0] == "overflow":
            assert dispatched == (metal and n % 2 == 0), result.stderr
        if not extra and not metal and n >= 6 and n % 2 == 0:
            heap = int(result.stderr.split(b"peak ")[1].split()[0])
            if data == frame:
                assert heap <= 8*(n**3+4*n*n), (n, heap)
            else:
                assert heap >= 16*n**3, (n, heap)
        return result.stdout

    output = invoke(frame)
    assert output == expected(data)
    # Too large for the conservative product bound, yet still finite.
    large = data.copy()
    large[1] = 2.0**900
    assert invoke(struct.pack(fmt, *large)) == expected(large)
    # An actual range miss or an overflow in the first producer must fail
    # without publishing the partial buffer, then allow a fresh invocation.
    data[1], data[n-1] = sys.float_info.max/2, -sys.float_info.max/2
    for reason, bad in [("short", frame[:-8]), ("overflow", struct.pack(fmt, *data))]:
        assert invoke(bad, reason) == b""
    assert invoke(frame) == output


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("driver", type=Path)
    parser.add_argument("--metal", action="store_true")
    args = parser.parse_args()
    program = args.driver.resolve()
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        build(program, tmp, SOURCE, True)
        for n in (3, 4, 5, 6, 8, 13, 32):
            compare(tmp / "worker", n)
        build(program, tmp, SOURCE.replace("pitch * ((1u64", "1u64 * ((1u64"), False)
        build(program, tmp, SOURCE.replace("digit + width - 1u64", "digit - 1u64"), False)
    if args.metal:
        with tempfile.TemporaryDirectory() as folder:
            tmp = Path(folder)
            build(program, tmp, SOURCE, True, metal=True)
            for n in (3, 4, 6, 13, 32):
                compare(tmp / "worker", n, metal=True)
