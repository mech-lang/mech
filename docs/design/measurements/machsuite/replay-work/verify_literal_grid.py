"""Cross-check paired conditional range folds against the previous compiler and a strict scalar oracle."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shutil

from recover_workers import REPOSITORY, read, run, write

SOURCE = """#ReduceRanges(xs<[f64]:1,8>, ys<[f64]:1,8>, lengths<[u64]:1,4>, point<u64>, start<u64>, end<u64>, sx<f64>, sy<f64>, scale<f64>) => <(f64, f64, u64)>
  | :Group(g<u64>, a<f64>, b<f64>)
  | :Items(g<u64>, k<u64>, stop<u64>, a<f64>, b<f64>)
  | :Done(a<f64>, b<f64>, g<u64>).
#ReduceRanges(xs, ys, lengths, point, start, end, sx, sy, scale) -> :Group(start, sx, sy)
  :Group(g, a, b)
    | g >= 4u64 -> :Done(a, b, g)
    | * -> {
        active := g < end
        low := g * 2u64 + 1u64
        high := (active? | true => low + lengths[g + 1u64] | false => low)
      } -> :Items(g, low, high, a, b)
  :Items(g, k, stop, a, b)
    | k >= stop -> :Group(g + 1u64, a, b)
    | xs[k] == xs[point] -> :Items(g, k + 1u64, stop, a, b)
    | * -> {
        dx := xs[point] - xs[k]
        dy := ys[k] - ys[point]
        term := (scale * 1.5 + 0.33) / (dx * dx + dy * dy) - 2.0
      } -> :Items(g, k + 1u64, stop, a + term * dx, b - term * dy)
  :Done(a, b, g) => (a, b, g).
#WithPayload(xs<[f64]:1,8>, ys<[f64]:1,8>, lengths<[u64]:1,4>, point<u64>, start<u64>, end<u64>, sx<f64>, sy<f64>, scale<f64>) => <(f64, f64, u64, [f64]:1,3)>
  | :Start
  | :Done(a<f64>, b<f64>, g<u64>, payload<[f64]:1,3>).
#WithPayload(xs, ys, lengths, point, start, end, sx, sy, scale) -> :Start
  :Start -> {
    (a, b, g) := #ReduceRanges(xs, ys, lengths, point, start, end, sx, sy, scale)
    payload := [scale | i <- 1u64..=3u64]
  } -> :Done(a, b, g, payload)
  :Done(a, b, g, payload) => (a, b, g, payload).
#WithPayload(xs<[f64]:1,8>, ys<[f64]:1,8>, lengths<[u64]:1,4>, point<u64>, start<u64>, end<u64>, sx<f64>, sy<f64>, scale<f64>)
"""

HARNESS = r"""
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::{Heap, mech_compact_allocate};
use std::ffi::c_void;

#[repr(C)]
struct Status { status: u64, origin: u64 }
unsafe extern "C" {
    fn SYMBOL(heap: *mut c_void, input: *const u64, output: *mut u64) -> Status;
}

fn borrowed(data: &[f64], len: u64) -> [u64; 6] {
    [data.as_ptr() as u64, len, data.len() as u64, 1, len, 0]
}

fn owned(heap: &mut Heap, data: &[f64], len: u64) -> [u64; 6] {
    let mut view = [0; 6];
    assert_eq!(unsafe { mech_compact_allocate(heap, data.len() as u64, 8, 8, 0, view.as_mut_ptr()) }, 0);
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), view[0] as *mut f64, data.len()) };
    [view[0], len, data.len() as u64, 1, len, view[5]]
}

fn check([point, start, end, xl, yl, data_kind]: [u64; 6], backing: u64, seed: u64) {
    let mut xs = [1., -0., 2., -3., 1., 1., f64::MAX, 2.];
    let mut ys = [0., 0., -1., 3., 0., 0., -f64::MAX, 2.];
    match data_kind {
        1 => { xs.fill(1.0); ys.fill(-0.0); }
        2 => xs[1] = f64::from_bits(0x7ff8_0000_0000_0003),
        3 => ys[4] = f64::INFINITY,
        4 => { xs.fill(0.0); ys.fill(-0.0); }
        _ => (),
    }
    let (sx, sy, scale): (f64, f64, f64) = match seed {
        1 => (-0.0, 0.0, 0.0),
        2 => (1e-310, -7.2, -1.25),
        3 => (0.0, -0.0, f64::INFINITY),
        _ => (0.125, 7.0, 1.5),
    };
    let mut heap = Heap::new();
    let (x, y) = match backing {
        0 => (borrowed(&xs,xl), borrowed(&ys,yl)),
        1 => (owned(&mut heap,&xs,xl), owned(&mut heap,&ys,yl)),
        2 => {
            ys = xs;
            (borrowed(&xs,xl), borrowed(&xs,yl))
        }
        3 => {
            ys = xs;
            let x = owned(&mut heap,&xs,xl);
            (x, [x[0],yl,8,1,yl,x[5]])
        }
        _ => unreachable!(),
    };
    let mut lengths = [2u64;4];
    let mut kl = 4u64;
    match data_kind {
        5 => lengths[3] = u64::MAX,
        6 => lengths.fill(0),
        7 => lengths = [0,2,0,1],
        8 => kl = 2,
        9 => lengths = [2,2,2,3],
        10 => lengths = [0,0,0,1],
        11 => kl = 0,
        12 => lengths = [3,3,1,1],
        13..=21 => lengths = [data_kind-13,0,0,0],
        _ => (),
    }
    let mut packet = [0; INPUT_WORDS];
    let table = if backing % 2 == 0 {
        [lengths.as_ptr() as u64,kl,4,1,kl,0]
    } else {
        owned(&mut heap, &lengths.map(f64::from_bits), kl)
    };
    packet[LENGTHS..LENGTHS+6].copy_from_slice(&table);
    packet[XS..XS+6].copy_from_slice(&x);
    packet[YS..YS+6].copy_from_slice(&y);
    packet[POINT] = point;
    packet[START] = start;
    packet[END] = end;
    packet[SX] = sx.to_bits();
    packet[SY] = sy.to_bits();
    packet[SCALE] = scale.to_bits();
    let mut output = [u64::MAX; 9];
    let status = unsafe { SYMBOL((&mut heap as *mut Heap).cast(), packet.as_ptr(), output.as_mut_ptr()) };
    let expected = (|| {
        let get = |data: &[f64], len, at: u64| {
            ((1..=len).contains(&at)).then(|| data[(at - 1) as usize])
        };
        let (mut a, mut b) = (sx, sy);
        for g in start..4 {
            let low = (g * 2).checked_add(if OFFSET {point} else {1})?;
            let high = if DIRECT || g < end {
                if g >= kl { return None; }
                low.checked_add(lengths[g as usize])?
            } else {low};
            for q in low..high {
                let x1 = get(&xs,xl,q)?;
                let x0 = get(&xs,xl,point)?;
                if SINGLE && x1 == x0 { continue; }
                let y1 = get(&ys,yl,q)?;
                let y0 = get(&ys,yl,point)?;
                if !SINGLE && x1 == x0 && y1 == y0 { continue; }
                let dx = x0 - x1;
                let dy = y1 - y0;
                let term = (scale * 1.5 + 0.33) / (dx * dx + dy * dy) - 2.0;
                a = a + term * dx;
                b = b - term * dy;
            }
        }
        Some([a.to_bits(), b.to_bits(), start.max(4)])
    })();
    assert_eq!(status.status == 0, expected.is_some(), "{point} {start} {end} {xl} {yl} {data_kind} {backing} {seed}");
    let payload = if let Some(bits) = expected {
        assert_eq!(output[2], bits[2]);
        for (a,b) in output.iter().zip(bits).take(2) {
            if f64::from_bits(b).is_nan() {
                assert!(f64::from_bits(*a).is_nan());
            } else {
                assert_eq!(*a,b);
            }
        }
        let [data,len,cap,rows,cols,owner] = <[u64;6]>::try_from(&output[3..]).unwrap();
        assert!(data != 0 && cap >= len && owner != 0);
        assert_eq!((len,rows,cols), (3,1,3));
        let payload = unsafe { std::slice::from_raw_parts(data as *const u64,3) };
        assert_eq!(payload, [scale.to_bits();3]);
        payload
    } else {
        assert_eq!(output, [u64::MAX; 9]);
        &[]
    };
    println!("{point} {start} {end} {xl} {yl} {data_kind} {backing} {seed} {} {} {:?} {payload:?} {} {}",
        status.status, status.origin, &output[..3], heap.counters.payload_requests, heap.counters.live_payload_bytes);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes,0);
}

fn main() {
    for n in 0..=8 {
        for point in 1..=8 {
            for seed in 0..4 {
                for backing in 0..4 { check([point,0,4,8,8,13+n],backing,seed); }
            }
        }
    }
    for case in [
        [1,0,4,8,8,0], [1,0,4,8,8,1], [1,0,4,8,8,2], [1,0,4,8,8,3],
        [1,0,4,8,8,4], [1,0,4,8,8,5], [1,0,4,8,8,6], [1,0,4,8,8,7],
        [1,0,4,8,8,8], [1,0,4,8,8,9], [1,0,4,8,8,10], [1,0,4,8,8,11],
        [1,0,4,8,8,12], [2,1,3,8,8,0], [4,1,4,8,8,2], [4,2,4,8,8,3],
        [8,0,4,8,8,0], [9,0,4,8,8,0], [0,0,4,8,8,0], [1,1,5,8,8,0],
        [1,0,4,7,8,0], [1,0,4,8,7,0], [2,0,4,8,6,1], [3,2,4,1,1,0],
        [1,0,4,8,0,1], [1,0,4,0,0,6], [9,2,4,0,0,6], [0,1,1,0,0,11],
        [1,0,0,0,0,0], [1,3,4,8,8,0], [1,4,4,0,0,11], [9,5,4,0,0,0],
        [1,u64::MAX,u64::MAX,0,0,11], [u64::MAX,0,0,0,0,6], [u64::MAX,0,5,8,8,7],
        [2,0,1,8,8,8], [1,0,2,8,8,8], [1,0,3,8,8,8], [1,0,3,8,8,5],
        [1,1,u64::MAX,8,8,7], [7,3,4,8,8,10], [1,2,2,8,0,11],
    ] {
        for backing in 0..=3 {
            for seed in 0..=3 { check(case, backing, seed); }
        }
    }
}
"""


def probe(driver, form, variant, folder, pair):
    folder.mkdir(parents=True)
    source = SOURCE
    if variant != 'plain':
        source = source.replace('xs[k] == xs[point]', 'xs[k] == xs[point] && ys[k] == ys[point]')
    if variant=='or':
        source = source.replace('xs[k] == xs[point] && ys[k] == ys[point] -> :Items(g, k + 1u64, stop, a, b)\n    | * -> {','xs[k] != xs[point] || ys[k] != ys[point] -> {').replace('b - term * dy)\n  :Done', 'b - term * dy)\n    | * -> :Items(g, k + 1u64, stop, a, b)\n  :Done')
    if variant == 'direct':
        source = source.replace('(active? | true => low + lengths[g + 1u64] | false => low)','low + lengths[g + 1u64]').replace('        active := g < end\n','')
    if variant == 'offset':
        source = source.replace('low := g * 2u64 + 1u64', 'low := g * 2u64 + point')
    if pair=='add':source=source.replace('b - term * dy','b + term * dy')
    if pair=='sub':source=source.replace('a + term * dx','a - term * dx')
    (folder / "main.mec").write_text(source)
    inputs = {name: {"u64": value} for name, value in dict(point=1, start=1, end=9).items()}
    for name in ("sx", "sy", "scale"):
        inputs[name] = 1.0
    for name in ("xs", "ys"):
        inputs[name] = dict(shape=[1,8], element="f64", values=[0.0]*8)
    inputs["lengths"] = dict(shape=[1,4],element="u64",values=[2]*4)
    write(folder / "inputs.json", inputs)
    command = "emit-compact" if form == "original" else "emit-compact-decoded"
    result = json.loads(run([driver, "main.mec", "inputs.json", "0", command+"=entry.o"], folder, "compile"))
    assert result["status"] == "ok", result
    metadata = read(folder / "entry.metadata.json")
    runs = metadata.get("ordered_float_range_folds", [])
    assert len(runs) == 1, (variant, form, runs)
    assert runs[0]["streams"] == 2 and runs[0]["accumulators"] == 2
    assert runs[0].get("outer_trip_limit") == 4, runs
    assert metadata["concrete_heap_context"] and metadata["output_words"] == 9
    code = HARNESS.replace("SYMBOL", metadata["symbol"]).replace("INPUT_WORDS", str(metadata["input_words"]))
    code = code.replace('SINGLE',str(variant=='plain').lower())
    code = code.replace("DIRECT", str(variant == "direct").lower()).replace("OFFSET",str(variant == "offset").lower())
    if pair=='add':code=code.replace('b = b - term * dy','b = b + term * dy')
    if pair=='sub':code=code.replace('a = a + term * dx','a = a - term * dx')
    for port in sorted(metadata["inputs"], key=lambda p:-len(p["name"])):
        name = bytes.fromhex(port["name"].removeprefix("mech-source-input-")).decode().upper()
        code = code.replace(name, str(port["input_offset"]))
    (folder / "probe.rs").write_text(code)
    shutil.copytree(REPOSITORY / "hosts/gpu/src/native_artifact/compact_runtime", folder / "compact_runtime")
    run(["rustc", "--edition=2024", "-O", "-C", "link-arg=entry.o", "probe.rs", "-o", "probe"], folder, "link")
    outcomes = run(["./probe"], folder, "execute").splitlines()
    write(folder / "outcomes.json", outcomes)
    return outcomes


def verify(before, candidate, out):
    def check(case):
        variant, form, pair = case
        label = f"{pair}/{variant}/{form}"
        a = probe(before, form, variant, out / label / "before", pair)
        b = probe(candidate, form, variant, out / label / "after", pair)
        if a != b:
            mismatch = next(((i, x, y) for i,(x,y) in enumerate(zip(a,b)) if x != y), None)
            raise AssertionError((label,len(a),len(b),mismatch))
        changed = (out/label/'before/entry.o').read_bytes() != (out/label/'after/entry.o').read_bytes()
        if variant=='plain': assert not changed
        print(label,len(b),"identical outcomes, object changed",changed,flush=True)
        return label,len(b)
    cases = [(v,f,p) for p in ('mixed','add','sub') for v in ("plain","direct","offset","and","or") for f in ("original","decoded")]
    with ThreadPoolExecutor(max_workers=2) as pool:
        write(out / "results.json", dict(pool.map(check,cases)))


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for name in ("baseline","candidate","out"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    verify(args.baseline.resolve(), args.candidate.resolve(), args.out.resolve())
