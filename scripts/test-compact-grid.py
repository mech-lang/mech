"""Exercise periodic grids, bit-selected transfers, and checked fallback."""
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
    #[cfg(shared_grid)]
    fn mech_metal_grid_allocate(bytes:usize)->*mut u8;
    #[cfg(shared_grid)]
    fn mech_metal_grid_release(ptr:*mut u8);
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
    #[cfg(shared_grid)]
    let shared=unsafe {
        heap.share_grid_pages(mech_metal_grid_allocate, mech_metal_grid_release);
        let ptr=mech_metal_grid_allocate(bytes.len());
        assert!(!ptr.is_null());
        // This input stays live across the synchronous call and is read only.
        ptr.copy_from_nonoverlapping(bytes.as_ptr(),bytes.len());
        input[start]=ptr as u64;
        ptr
    };
    let status=unsafe {mech_compact_closed_v2((&mut heap as *mut Heap).cast(),input.as_ptr(),out.as_mut_ptr())};
    assert!(data.iter().flat_map(|x|x.to_le_bytes()).eq(bytes.iter().copied()));
    eprintln!("peak {}",heap.counters.peak_payload_bytes);
    eprintln!("team {} {}",heap.parallel_peak_workers,heap.parallel_batches);
    if args.len()==3 {
        assert_ne!(status.status,0);
        assert_eq!(out,[0;6]);
        if args[2]=="overflow" {assert_eq!(status.status,1);}
    } else {
        assert_eq!(status.status,0,"origin {}",status.origin);
        let [ptr,k,cap,r,c,_]=out;
        assert!(ptr!=0 && k<=cap && r==1 && c==k);
        let buffer=unsafe {std::slice::from_raw_parts(ptr as *const u8,k as usize * 8)};
        std::io::stdout().write_all(buffer).unwrap();
    }
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes,0);
    #[cfg(shared_grid)]
    unsafe {
        assert_eq!(std::slice::from_raw_parts(shared,bytes.len()),bytes.as_slice());
        mech_metal_grid_release(shared);
    }
}
"""


def build(driver, tmp, source, eligible, metal=False, positions=None, compressed=None, repeated=False, banded=False, workers=1):
    env = {k: v for k, v in os.environ.items() if not k.startswith("MECH_")}
    if workers > 1:
        env["MECH_COMPACT_GRID_WORKERS"] = str(workers)
    if metal:
        env["MECH_COMPACT_METAL_GRIDS"] = "transfers" if metal == "transfers" else "1"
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
        if compressed is not None:
            assert any(p.get("compression_bound") is not None for p in plans) == compressed, plans
            for plan in plans:
                if plan.get("compression_phase") is not None:
                    if metal:
                        assert plan["selected"]["metal"]
                    else:
                        assert plan["selected"]["code_bytes"] > 0 and plan["selected"]["stack_bytes"] >= 0
        elif positions == "stream":
            assert any(s.get("stream") for s in meta.get("indexed_scans", [])) == eligible
        elif positions == "grid-cut":
            assert any(p.get("zero_terms") for p in plans) == eligible, plans
        elif positions:
            kinds = [m["kind"] for m in meta.get("indexed_scans", [])]
            assert (positions in kinds) == eligible, (kinds, source)
        else:
            assert bool(plans) == eligible, plans
        if banded:
            assert any(p.get("strips") and p["saved_vector_ops"] >= 6 for p in plans), plans
        elif repeated:
            assert any(p.get("repeated_input") is not None for p in plans), plans
        elif eligible and not positions and compressed is None:
            assert all(p["metal"] == bool(metal) for p in plans), plans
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
        if metal == "transfers":
            cmd += ["--cfg", "shared_grid"]
    subprocess.run(API["compact_runtime_link"](cmd, obj), cwd=tmp, check=True)


def compare(worker, n, metal=False, compressed=False, phase=None):
    rng = random.Random(n)
    data = [rng.uniform(-10, 10) for _ in range(n**3)]
    fmt = f"<{len(data)}d"

    def difference(xs, stride):
        def at(i, step):
            lane = i//stride % n
            return xs[i + ((lane+step) % n - lane)*stride]
        return [at(i, 1) - at(i, -1) for i in range(n**3)]

    def expected(xs):
        a = difference(xs if compressed else [2*x for x in xs], 1)
        values = [0.5*x - y + z for x, y, z in
                  zip(a, difference(a, n), difference(a, n*n), strict=True)]
        if phase:
            values = [v for i, v in enumerate(values)
                      if tuple(i // step % n % 2 for step in (1, n, n*n)) == phase]
        elif compressed:
            values = values[1::4]
        return struct.pack(f"<{len(values)}d", *values)

    frame = struct.pack(fmt, *data)
    def invoke(data, *extra):
        result = subprocess.run([worker, str(n), *extra], input=data, capture_output=True, check=True)
        dispatched = b"metal-grid " in result.stderr
        if not extra or extra[0] == "overflow":
            assert dispatched == (metal and n % 2 == 0), result.stderr
        if compressed and not extra and (n & (n-1)) == 0:
            heap = int(result.stderr.split(b"peak ")[1].split()[0])
            if data == frame:
                assert heap == 8*(n**3//(8 if phase else 4)), (n, heap)
            else:
                assert heap >= 8*n**3, (n, heap)
        elif not compressed and not extra and not metal and n >= 6 and n % 2 == 0:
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
    # For filtered grids on even sides the exceptional x difference is
    # at an even coordinate. No retained cell depends on that value.
    limit = sys.float_info.max if compressed else sys.float_info.max/2
    data[1], data[n-1] = limit, -limit
    for reason, bad in [("short", frame[:-8]), ("overflow", struct.pack(fmt, *data))]:
        assert invoke(bad, reason) == b""
    if n >= 8:
        # Put the overflowing pair at x=2, followed by finite pairs.
        # An accumulated SIMD flag must survive until the end of the row.
        interior = [0.] * n**3
        interior[3], interior[1] = limit, -limit
        assert invoke(struct.pack(fmt, *interior), "overflow") == b""
    assert invoke(frame) == output


def positions(driver):
    # Test other ranks, residue classes and fills. Non-powers of two and
    # incomplete periods must still run their ordinary checked loops.
    preface = "samples := Data<[f64]:1,_>\nwidth := side<u64>\n"
    condition = "t % 2u64 == 0u64 && (t / width) % 2u64 == 1u64"
    rank = "(t % width) / 2u64 + (width / 2u64) * (t / (width * 2u64))"
    for rank_two in (False, True):
        if rank_two:
            extent, pred, index = "(width * width)", condition, rank
            lengths = (4, 6, 8, 10, 16, 32)
        else:
            extent, pred, index = "width", "t % 4u64 == 2u64", "t / 4u64"
            lengths = (4, 7, 8, 11, 16, 64)
        for expanding in (False, True):
            mode = "expand-positions" if expanding else "compress-positions"
            fill = 0.0 if rank_two else 3.25
            pick = f"[( {pred}? | true => samples[({index}) + 1u64] | false => {fill}) | t <- 0u64..{extent}]"
            gather = f"[samples[t + 1u64] | t <- 0u64..{extent}, {pred}]"
            source = preface + (pick if expanding else gather) + "\n"
            with tempfile.TemporaryDirectory() as folder:
                tmp = Path(folder)
                build(driver, tmp, source, True, positions=mode)
                for n in lengths:
                    size = n*n if rank_two else n
                    kept = [i for i in range(size) if (i % 2 == 0 and (i//n) % 2 == 1
                                                       if rank_two else i % 4 == 2)]
                    count = len(kept) if expanding else size
                    raw = [struct.pack("<d", i - 2.25) for i in range(count)]
                    # Byte-preserving moves include signed zeros and subnormals.
                    raw[0] = struct.pack("<d", -0.)
                    raw[-1] = struct.pack("<Q", 1)
                    if expanding:
                        expected = [struct.pack("<d", fill)] * size
                        for i, j in enumerate(kept):
                            expected[j] = raw[i]
                    else:
                        expected = [raw[i] for i in kept]
                    args = [tmp/"worker", str(n)]
                    call = subprocess.run(args, input=b"".join(raw), capture_output=True)
                    assert call.returncode == 0 and call.stdout == b"".join(expected), (n, mode, call.stderr)
                    # Missing a selected element must reach the checked read.
                    short = raw[:-1] if expanding else raw[:kept[-1]]
                    if short:
                        fail = subprocess.run([*args, "short"], input=b"".join(short), capture_output=True)
                        assert fail.returncode == 0 and not fail.stdout, fail.stderr
                if expanding:
                    wrong = source.replace(f"({index})", "(t / 8u64)")
                    build(driver, tmp, wrong, False, positions=mode)
                else:
                    build(driver, tmp, source.replace("t + 1u64", "t + 2u64"), False, positions=mode)


def expanded_grid(driver, metal=False, workers=1):
    # A mixed parity selection, noncommutative taps and a zero fill.
    # A position on the opposite side of any seam may carry negative zero.
    for phase in ((0, 1, 0), (1, 0, 1)):
        pred = (f"t % 2u64 == {phase[0]}u64 && (t / width) % 2u64 == {phase[1]}u64"
                f" && (t / (width * width)) % 2u64 == {phase[2]}u64")
        index = ("(t % width) / 2u64 + (width / 2u64) * (((t / width) % width) / 2u64"
                 " + (width / 2u64) * (t / (width * width * 2u64)))")
        expand = (f"[( {pred}? | true => input[({index}) + 1u64] | false => 0.0)"
                  " | t <- 0u64..(width * width * width)]")
        source = SOURCE.replace("samples := input * 2.0\nwidth := side<u64>",
                                "width := side<u64>\nsamples := " + expand)
        if phase[0]:
            # This projection crosses a locally constructed product with
            # permuted fields. The layout decides which scalar to read.
            source = ("<factors> := <{gain<f64>, spare<f64>}>\n" +
                      source.replace("a := transform(samples, width, 1u64)",
                                     "parameters<factors> := {spare: 3.0, gain: 0.5}\n"
                                     "k := parameters.gain\n"
                                     "a := transform(samples, width, 1u64)").replace("a * 0.5", "a * k"))
        with tempfile.TemporaryDirectory() as folder:
            tmp = Path(folder)
            compute = SOURCE.replace("input * 2.0", "input").replace("a * 0.5", "f := a * 0.5")
            gather = f"[f[t + 1u64] | t <- 0u64..(width * width * width), {pred}]"
            build(driver, tmp, compute + gather + "\n", True, compressed=True, metal=metal, workers=workers)
            for n in (4, 6, 8, 16, 64) if workers > 1 else (4, 6, 8, 16):
                compare(tmp / "worker", n, compressed=True, phase=phase, metal=metal)
        with tempfile.TemporaryDirectory() as folder:
            tmp = Path(folder)
            build(driver, tmp, source, True, positions="expanded-grid", metal=metal)
            for n in (4, 6, 8, 16):
                h = n // 2
                rng = random.Random(n)
                values = [rng.random() - 0.5 for _ in range(h**3)]
                values[:3] = [-0., -5e-324, 5e-324]

                def invoke(xs, *extra):
                    frame = struct.pack(f"<{len(xs)}d", *xs)
                    run = subprocess.run([tmp / "worker", str(n), *extra],
                                         input=frame, capture_output=True, check=True)
                    if metal and not extra and xs is values and n != 6 and max(map(abs,xs)) <= 1:
                        assert f"metal-domain {n} 4".encode() in run.stderr, run.stderr
                    peak = int(run.stderr.split(b"peak ")[1].split()[0])
                    return run.stdout, peak

                def reference(xs):
                    g = [0.] * n**3
                    for i, v in enumerate(xs):
                        x, y, z = (2 * (i // stride % h) + p
                                   for stride, p in zip((1, h, h*h), phase, strict=True))
                        g[x+n*(y+n*z)] = v

                    def diff(grid, stride):
                        def at(i, d):
                            k = i // stride % n
                            return grid[i + ((k+d) % n - k) * stride]
                        return [at(i, 1) - at(i, -1) for i in range(n**3)]
                    a = diff(g, 1)
                    result = [0.5*x-y+z for x, y, z in zip(a, diff(a, n), diff(a, n*n), strict=True)]
                    return struct.pack(f"<{n**3}d", *result)

                actual, peak = invoke(values)
                assert actual == reference(values), (n, phase)
                if n != 6:
                    assert peak == 8*n**3, (n, phase, peak)
                assert invoke(values[:-1], "short")[0] == b""
                values[0] = 2.0**900
                actual, peak = invoke(values)
                assert actual == reference(values) and peak > 8*n**3
                values[:2] = [sys.float_info.max, -sys.float_info.max]
                assert invoke(values, "overflow")[0] == b""
            # A second use makes the intermediate observable.
            escaped = source.replace("\na * ", "\nresult := a * ") + "[result, samples]\n"
            build(driver, tmp, escaped, False, positions="expanded-grid")


def difference(n, values, stride):
    def at(i, delta):
        x = i // stride % n
        return values[i + ((x + delta) % n - x) * stride]
    return [at(i, 1) - at(i, -1) for i in range(len(values))]


def streamed_grids(driver, workers=1):
    # A different expansion phase on each side of the addition. Move
    # through three different noncommutative graphs and two scalar prefixes.
    def expand(x, y, z, fill):
        return f"""[( t % 2u64 == {x}u64 && (t / width) % 2u64 == {y}u64 && (t / (width * width)) % 2u64 == {z}u64?
  | true => input[((t % width) / 2u64 + (width / 2u64) * (((t / width) % width) / 2u64 + (width / 2u64) * (t / (width * width * 2u64)))) + 1u64]
  | false => {fill}) | t <- 0u64..(width * width * width)]"""

    source = (SOURCE.split("samples :=")[0] + "width := side<u64>\n"
              + "past := " + expand(0, 1, 0, 1.0) + "\nsamples := " + expand(1, 0, 1, 0.0) + """
a := transform(samples, width, 1u64)
b := transform(a, width, width)
c := transform(a, width, width * width)
first := a * 0.5 - b + c
coeff := {spare: 0.0, gain: (1.0 / 4.0)}
k := coeff.gain
m := coeff.spare
d := transform(first, width, 1u64)
e := transform(d, width, width)
f := transform(d, width, width * width)
mid := k * d - e + m * f
q := 1.0 / 8.0
x := transform(mid, width, 1u64)
y := transform(x, width, width)
z := transform(x, width, width * width)
result := past + (first - (q * x + y - z))
""")
    for square in (True, False):
        with tempfile.TemporaryDirectory() as folder:
            tmp = Path(folder)
            build(driver, tmp, source + ("result * result\n" if square else "result\n"),
                  True, positions="expanded-grid", workers=workers)
            meta = json.loads((tmp / "emit-compact.metadata.json").read_text())
            expansion, = [s for s in meta["indexed_scans"] if s.get("stream")]
            assert expansion["unobserved_fill_sign"] == square
            stream = expansion["stream"]
            stages = stream["stages"]
            assert len(stages) == 3 + (workers > 1) and all(s["code_bytes"] > 0 and s["stack_bytes"] >= 0 for s in stages)
            assert stages[1]["zero_terms"] == square, stages
            for n in (8, 32, 64, 128) if square else (64,):
                h = n//2
                rng = random.Random(n)
                data = [rng.uniform(-1., 1.) for _ in range(h**3)]
                data[:4] = [-0., 0., -5e-324, 5e-324]

                def fill(values, default, phase):
                    grid = [default] * n**3
                    for i, v in enumerate(values):
                        x, y, z = (2*(i//s % h) + p for s, p in zip((1, h, h*h), phase, strict=True))
                        grid[x+n*(y+n*z)] = v
                    return grid

                def axes(grid):
                    x = difference(n, grid, 1)
                    return zip(x, difference(n, x, n), difference(n, x, n*n), strict=True)

                def reference(values):
                    first = [0.5*x-y+z for x, y, z in axes(fill(values, 0., (1, 0, 1)))]
                    mid = [0.25*x-y+0.*z for x, y, z in axes(first)]
                    past = fill(values, 1., (0, 1, 0))
                    result = [a + (b - (0.125*x+y-z)) for a, b, (x, y, z)
                              in zip(past, first, axes(mid), strict=True)]
                    if square:
                        result = [v*v for v in result]
                    return struct.pack(f"<{len(result)}d", *result)

                def run(values, *extra):
                    frame = struct.pack(f"<{len(values)}d", *values)
                    proc = subprocess.run([tmp / "worker", str(n), *extra], input=frame,
                                          capture_output=True, check=True)
                    if not extra and workers > 1 and n >= 128:
                        assert b"team 2 " in proc.stderr, proc.stderr
                    return proc.stdout, int(proc.stderr.split(b"peak ")[1].split()[0])

                actual, peak = run(data)
                assert actual == reference(data), (n, square)
                if n >= stream["band_rows"]:
                    rows = stream["band_rows"] + stream["halo_rows"]
                    lanes = min(workers, n // stream["band_rows"])
                    assert peak == 8*(n**3 + lanes*(n*rows + stream["padding_words"])*stream["scratch_planes"]), peak
                if n == 64:
                    assert run(data[:-1], "short")[0] == b""
                    data[:2] = [sys.float_info.max, -sys.float_info.max]
                    assert run(data, "overflow")[0] == b""
            if not square:
                # A private intermediate escapes through a second use.
                build(driver, tmp, source + "[result, mid]\n", False, positions="stream")


def zero_product(driver):
    # Overflow in c is the only failing operation. Removing the zero
    # term without a finite proof would incorrectly return an all-zero row.
    src = SOURCE.replace("input * 2.0", "input").replace(
        "a * 0.5 - b + c",
        "t := 0.0 * a - b + 0.0 * c\nholder := {grid: t, gain: 0.5}\nu := holder.grid\nu * u")
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        build(driver, tmp, src, True, positions="grid-cut")
        n = 8
        data = [0.] * n**3
        for y in range(n):
            data[1 + y*n + n*n] = sys.float_info.max
            data[1 + y*n + (n-1)*n*n] = -sys.float_info.max
        fmt = f"<{len(data)}d"
        cmd = [tmp / "worker", str(n)]
        assert subprocess.check_output([*cmd, "overflow"], input=struct.pack(fmt, *data)) == b""
        for bound in (0., 1., 2.**900):
            values = [bound if x > 0 else -bound if x else x for x in data]
            actual = subprocess.check_output(cmd, input=struct.pack(fmt, *values))
            assert actual == bytes(8*n**3)
        # Keep one additional user that reads the actual zero bits. A
        # successful square on a different path cannot justify elision.
        build(driver, tmp, src.replace("u * u", "[u * u, u]"), False, positions="grid-cut")
        # A direct output and a reciprocal can both observe a zero sign.
        plain = src.split("holder :=")[0]
        build(driver, tmp, plain + "t\n", False, positions="grid-cut")
        build(driver, tmp, plain + "1.0 / t\n", False, positions="grid-cut")


def consecutive_grids(driver):
    # The second consumer squares twice, so its admissible exponent
    # is smaller than the first one's. It must rescan a loose bound.
    source = SOURCE.replace("a * 0.5 - b + c", "phase := a * 0.5 - b + c") + """x := transform(phase, width, 1u64)
y := transform(x, width, width)
z := transform(x, width, width * width)
p := x - y + z
q := p * p
q * q
"""
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        build(driver, tmp, source, True)
        meta = json.loads((tmp / "emit-compact.metadata.json").read_text())
        plans = [m["grid_fusion"] for m in meta["range_run_maps"] if "grid_fusion" in m]
        limits = [p["reuse"]["exponent"] for p in plans if p["tracked_bound_output"]]
        assert any(p["tracked_bound_inputs"] and p["reuse"]["exponent"] < limit
                   for p in plans if p.get("reuse") for limit in limits), plans
        for n in (4, 6, 8, 16):
            fmt = f"<{n**3}d"

            def stage(values, scale):
                a = difference(n, values, 1)
                return [x * scale - y + z for x, y, z in
                        zip(a, difference(n, a, n), difference(n, a, n*n), strict=True)]

            for exponent in (-1000, 0, 50, 200, 257, 501, 513):
                rng = random.Random(n)
                xs = [rng.uniform(-1., 1.) * 2.**exponent for _ in range(n**3)]
                xs[-3:] = [-0., 5e-324, -5e-324]
                p = stage(stage([2*x for x in xs], 0.5), 1.)
                result = [(x*x)*(x*x) for x in p]
                overflow = any(x == float("inf") for x in result)
                exe = [tmp / "worker", str(n)]
                if overflow:
                    exe.append("overflow")
                output = subprocess.check_output(exe, input=struct.pack(fmt, *xs))
                assert output == (b"" if overflow else struct.pack(fmt, *result)), (n, exponent)


def through_states(driver):
    # An immutable input forces a fresh first result. Its exponent must
    # follow the complete view through the tag and tuple, including when
    # the next stencil needs a much tighter bound to square twice.
    source = SOURCE.split("input :=")[0] + """
#Relay(data<[f64]:1,_>, width<u64>) => <[f64]:1,_>
  | :Prepare
  | :Pass(first<[f64]:1,_>, original<[f64]:1,_>)
  | :Use(reference<[f64]:1,_>, samples<[f64]:1,_>)
  | :Done(result<[f64]:1,_>).
#Relay(data, width) -> :Prepare
  :Prepare -> {
      a := transform(data, width, 1u64)
      b := transform(a, width, width)
      c := transform(a, width, width * width)
      next := a * 0.5 - b + c
    } -> :Pass(next, data)
  :Pass(first, original) -> :Use(original, first)
  :Use(reference, samples) -> {
      x := transform(samples, width, 1u64)
      y := transform(x, width, width)
      z := transform(x, width, width * width)
      p := x - y + z
      q := p * p
    } -> :Done(reference + q * q)
  :Done(result) => result.

#Relay(Data<[f64]:1,_>, side<u64>)
"""
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        build(driver, tmp, source, True)
        meta = json.loads((tmp / "emit-compact.metadata.json").read_text())
        plans = [m["grid_fusion"] for m in meta["range_run_maps"] if "grid_fusion" in m]
        assert any(p["measured_bound_output"] and not p["reuse"] for p in plans), plans
        assert any(p["tracked_bound_inputs"] and p["reuse"] for p in plans), plans
        for n in (4, 6, 16):
            def stage(values, scale):
                a = difference(n, values, 1)
                return [scale*x - y + z for x, y, z in
                        zip(a, difference(n, a, n), difference(n, a, n*n), strict=True)]

            fmt = f"<{n**3}d"
            for i in (0, 1, n**3//2 + 2, n**3 - 1):
                for e in (-1074, 0, 200, 280, 970):
                    xs = [-0., 0.] * (n**3 // 2)
                    xs[i] = -(2.**e)
                    values = stage(stage(xs, 0.5), 1.)
                    result = [v + (p*p)*(p*p) for v, p in zip(xs, values, strict=True)]
                    overflow = any(x == float("inf") for x in result)
                    exe = [tmp / "worker", str(n)] + (["overflow"] if overflow else [])
                    actual = subprocess.check_output(exe, input=struct.pack(fmt, *xs))
                    assert actual == (b"" if overflow else struct.pack(fmt, *result)), (n, i, e)


def repeated_peer(driver):
    source = SOURCE.split("input :=")[0] + """
#Repeat(signal<[f64]:1,_>, width<u64>) => <[f64]:1,_>
  | :Step(samples<[f64]:1,_>, left<u64>)
  | :Done(result<[f64]:1,_>).
#Repeat(signal, width) -> :Step(signal * 2.0, 2u64)
  :Step(samples, left)
    | left == 0u64 -> :Done(samples)
    | * -> {
        a := transform(samples, width, 1u64)
        b := transform(a, width, width)
        c := transform(a, width, width * width)
        next := signal - (a * 0.5 - b + c)
      } -> :Step(next, left - 1u64)
  :Done(result) => result.

#Repeat(Data<[f64]:1,_>, side<u64>)
"""
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        build(driver, tmp, source, True, repeated=True)
        for n in (4, 32, 34, 64):
            # Full repeats, split rows, partial blocks and a block whose
            # only difference is the sign bit of the very last zero.
            block = 128 * 1024 // 8
            xs = [0.0] * n**3
            if len(xs) >= 2*block:
                xs[2*block-1] = -0.0
            if len(xs) >= 3*block:
                for j in range(0, len(xs), block):
                    xs[j+1] = 0.25
                xs[-3] = 0.125
            fmt = f"<{len(xs)}d"
            actual = subprocess.check_output([tmp / "worker", str(n)], input=struct.pack(fmt, *xs))
            result = [x*2 for x in xs]
            for _ in range(2):
                a = difference(n, result, 1)
                b = difference(n, a, n)
                c = difference(n, a, n*n)
                result = [x - (p*0.5 - q + r) for x, p, q, r in zip(xs, a, b, c, strict=True)]
            assert actual == struct.pack(fmt, *result), n


def banded_grid(driver, workers=1, metal=False):
    source = SOURCE.split("samples :=")[0] + """width := side<u64>
x := transform(input, width, 1u64)
xy := transform(x, width, width)
plane := x + transform(input, width, width)
below := transform(xy, width, width * width)
above := transform(plane, width, width * width)
x - (below + above)
"""
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        build(driver, tmp, source, True, banded=not metal, workers=workers, metal=metal)
        for n in (4, 6, 14, 34, 66):
            rng = random.Random(n)
            xs = [rng.uniform(-20, 20) for _ in range(n**3)]
            xs[1::97] = [-0.0] * len(xs[1::97])
            fmt = f"<{len(xs)}d"

            x = difference(n, xs, 1)
            xy = difference(n, x, n)
            plane = [a + b for a, b in zip(x, difference(n, xs, n), strict=True)]
            result = [a - (b + c) for a, b, c in
                      zip(x, difference(n, xy, n*n), difference(n, plane, n*n), strict=True)]
            exe = [tmp / "worker", str(n)]
            proc = subprocess.run(exe, input=struct.pack(fmt, *xs), capture_output=True, check=True)
            assert proc.stdout == struct.pack(fmt, *result), n
            if workers > 1 and n >= 64:
                assert f"team {workers} ".encode() in proc.stderr, proc.stderr
            if metal:
                assert f"metal-domain {n} 2".encode() in proc.stderr, proc.stderr
            xs[-4], xs[-2] = sys.float_info.max, -sys.float_info.max
            assert subprocess.check_output([*exe, "overflow"], input=struct.pack(fmt, *xs)) == b""



def metal_update(driver):
    # A last-use pointwise addend is safe to update, but the shifted
    # operand still needs its entire original backing. Test both the
    # bound hit and the large-value fallback on non-power-of-two sides.
    source = SOURCE.replace("samples := input * 2.0", "previous := input * 2.0\nsamples := input")
    source = source.replace("a * 0.5 - b + c", "previous + (a * 0.5 - b + c)")
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        build(driver, tmp, source, True, metal="transfers")
        for n in (4, 18, 32):
            fmt = f"<{n**3}d"
            for exponent in (-1000, 0, 32, 700):
                rng = random.Random(n)
                xs = [rng.uniform(-1., 1.) * 2.**exponent for _ in range(n**3)]
                xs[-3:] = [-0., 5e-324, -5e-324]
                a = difference(n, xs, 1)
                result = [2*v + (x*0.5-y+z) for v, x, y, z in
                          zip(xs, a, difference(n, a, n), difference(n, a, n*n), strict=True)]
                run = subprocess.run([tmp/"worker", str(n)], input=struct.pack(fmt, *xs),
                                     capture_output=True, check=True)
                assert run.stdout == struct.pack(fmt, *result), (n, exponent)
                tag = 5 if exponent < 500 else 2
                assert f"metal-domain {n} {tag}".encode() in run.stderr, run.stderr
        # At 128³ both the retained input and the writable destination
        # use shared buffers. A constant signal has zero periodic differences.
        run = subprocess.run([tmp/"worker", "128"], input=struct.pack("<d", 1.) * 128**3,
                             capture_output=True, check=True)
        assert run.stdout == struct.pack("<d", 2.) * 128**3
        assert b"metal-domain 128 5" in run.stderr, run.stderr


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("driver", type=Path)
    parser.add_argument("--metal", action="store_true")
    args = parser.parse_args()
    program = args.driver.resolve()
    positions(program)
    expanded_grid(program)
    streamed_grids(program)
    zero_product(program)
    consecutive_grids(program)
    through_states(program)
    repeated_peer(program)
    banded_grid(program)
    banded_grid(program, workers=4)
    expanded_grid(program, workers=3)
    streamed_grids(program, workers=4)
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        expression = SOURCE.replace("input * 2.0", "input").replace("a * 0.5", "f := a * 0.5")
        gather = "[f[t + 1u64] | t <- 0u64..(width * width * width), t % 4u64 == 1u64]"
        build(program, tmp, expression + gather + "\n", True, compressed=True)
        for n in (4, 6, 8, 13, 32):
            compare(tmp / "worker", n, compressed=True)
        # Retaining the full producer prevents the filtered traversal.
        build(program, tmp, expression + "g := " + gather + "\n[f, g]\n", False, compressed=False)
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        build(program, tmp, SOURCE, True)
        for n in (3, 4, 5, 6, 8, 13, 32):
            compare(tmp / "worker", n)
        build(program, tmp, SOURCE.replace("pitch * ((1u64", "1u64 * ((1u64"), False)
        build(program, tmp, SOURCE.replace("digit + width - 1u64", "digit - 1u64"), False)
    if args.metal:
        metal_update(program)
        expanded_grid(program, metal="transfers")
        banded_grid(program, metal="transfers")
        with tempfile.TemporaryDirectory() as folder:
            tmp = Path(folder)
            build(program, tmp, SOURCE, True, metal=True)
            for n in (3, 4, 6, 13, 32):
                compare(tmp / "worker", n, metal=True)
