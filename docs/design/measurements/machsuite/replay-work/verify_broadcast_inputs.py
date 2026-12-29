"""Compare indexed floating range folds and original checked execution."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shutil

from recover_workers import REPOSITORY, read, run, write

SOURCE = """#Accumulate(xs<[f64]:1,8>, ys<[f64]:1,8>, keys<[u64]:1,32>, point<u64>, start<u64>, end<u64>, sx<f64>, sy<f64>, scale<f64>) => <(f64, f64, u64, [f64]:1,3)>
  | :Start
  | :Carry(payload<[f64]:1,3>, row<u64>, q<u64>, upper<u64>, a<f64>, b<f64>)
  | :Done(a<f64>, b<f64>, q<u64>, payload<[f64]:1,3>).
#Accumulate(xs, ys, keys, point, start, end, sx, sy, scale) -> :Start
  :Start -> {
    payload := [scale | i <- 1u64..=3u64]
  } -> :Carry(payload, point, start, end, sx, sy)
  :Carry(payload, row, q, upper, a, b)
    | q >= upper -> :Done(a, b, q, payload)
    | * -> {
        k := keys[(row - 1u64) * 4u64 + q]
        dx := xs[row] - xs[k + 1u64]
        dy := ys[k + 1u64] - ys[row]
        term := scale / (dx * dx + dy * dy)
      } -> :Carry(payload, row, q + 1u64, upper, a + term * dx, b - term * dy)
  :Done(a, b, q, payload) => (a, b, q, payload).
#Accumulate(xs<[f64]:1,8>, ys<[f64]:1,8>, keys<[u64]:1,32>, point<u64>, start<u64>, end<u64>, sx<f64>, sy<f64>, scale<f64>)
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
    let mut keys = std::array::from_fn::<_, 32, _>(|i| ((i*3+2)%8) as u64);
    let mut kl = 32u64;
    match data_kind {
        10..=17 => keys[(data_kind - 10) as usize] = u64::MAX,
        18 => { keys[1]=8;keys[3]=u64::MAX; }
        19 => { keys[0]=u64::MAX;keys[2]=8; }
        5 => keys[6] = u64::MAX,
        6 => keys[7] = 8,
        7 => keys.fill(0),
        8 => kl = 6,
        9 => keys[6] = 7,
        _ => (),
    }
    let mut packet = [0; INPUT_WORDS];
    let table = if backing % 2 == 0 {
        [keys.as_ptr() as u64,kl,32,1,kl,0]
    } else {
        owned(&mut heap, &keys.map(f64::from_bits), kl)
    };
    packet[KEYS..KEYS+6].copy_from_slice(&table);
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
        for q in start..end {
            let slot = point.checked_sub(1)?.checked_mul(4)?.checked_add(q)?;
            if !(1..=kl).contains(&slot) { return None; }
            let index = keys[(slot - 1) as usize].checked_add(1)?;
            let x0 = get(&xs,xl,point)?;
            let x1 = get(&xs,xl,index)?;
            let y0 = get(&ys,yl,point)?;
            let y1 = get(&ys,yl,index.checked_add(Y_SHIFT)?)?;
            let dx = x0 - x1;
            let dy = y1 - y0;
            let term = scale / (dx * dx + dy * dy);
            a = a + term * dx;
            b = b - term * dy;
        }
        Some([a.to_bits(), b.to_bits(), start.max(end)])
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
    for case in [
        [1,1,5,8,8,10], [1,1,5,8,8,11], [1,1,5,8,8,12], [1,1,5,8,8,13],
        [1,1,5,8,8,14], [1,1,5,8,8,15], [1,1,5,8,8,16], [1,1,5,8,8,17],
        [1,1,5,8,8,18], [1,1,5,8,8,19], [1,3,5,8,8,19], [1,5,5,8,8,18],
        [1,2,9,8,8,0], [1,3,9,8,8,0], [1,4,9,8,8,0], [1,5,9,8,8,0], [1,6,9,8,8,0], [1,7,9,8,8,0], [1,8,9,8,8,0], [1,9,9,8,8,0],
        [7,1,8,8,8,0], [8,1,8,8,8,0], [8,4,9,8,8,1], [8,5,5,0,0,0], [0,1,1,0,0,0], [u64::MAX,5,9,8,8,0],
        [1,1,6,8,5,7], [1,2,5,8,5,0], [1,2,6,8,4,0], [1,1,9,8,8,5], [1,1,9,8,8,6], [1,1,9,8,8,7], [1,1,9,8,8,8],
        [1,1,9,8,7,9], [1,1,9,7,8,9], [1,6,9,8,8,5], [1,7,8,8,8,6],
        [1,1,33,8,8,0], [1,1,34,8,8,0], [1,1,9,8,8,4], [1,5,10,8,8,7],
        [u64::MAX,1,5,8,8,0], [u64::MAX,6,4,8,8,0], [1u64<<62,1,9,8,8,0],
        [2,u64::MAX-1,u64::MAX,8,8,0], [2,0,4,8,8,0], [1,32,33,8,8,0],
        [1,1,9,8,8,0], [2,2,7,8,8,0], [5,1,7,8,8,1], [5,1,7,8,8,4],
        [1,1,8,8,8,2], [2,2,6,8,8,3], [7,7,9,8,8,0],
        [0,4,4,0,0,0], [9,6,5,8,8,0], [5,0,9,8,8,0], [8,1,9,7,8,0],
        [6,2,9,8,6,0], [0,2,5,8,8,0], [1,1,9,8,3,1],
        [4,7,9,8,8,0], [1,u64::MAX-1,u64::MAX,8,8,0],
        [1,1,u64::MAX,8,8,1], [1,0,0,8,8,4], [1,3,9,8,1,1],
    ] {
        for backing in 0..=3 {
            for seed in 0..=3 { check(case, backing, seed); }
        }
    }
}
"""


def probe(driver, form, variant, folder, new, pair):
    folder.mkdir(parents=True)
    limit={'shorter':5, 'overlap':7,'parallel':9, 'too_long':34, 'dynamic':None}.get(variant,5)
    source = SOURCE if limit is None else SOURCE.replace("q >= upper",f"q >= {limit}u64")
    selected=variant!='shifted'
    if variant == 'shifted':
        source = source.replace('ys[k + 1u64]','ys[k + 2u64]')
    if variant == 'parallel':
        source = source.replace('dy := ys[k + 1u64] - ys[row]', 'dy := (ys[k + 1u64] - ys[row]) + xs[q]')
    if variant == 'shorter':
        source = source.replace('ys<[f64]:1,8>','ys<[f64]:1,5>')
    if variant == 'external':
        source = source.replace('keys[(row - 1u64)', 'keys[(point - 1u64)')
    if pair=='add': source=source.replace("b - term * dy","b + term * dy")
    if pair=='sub': source=source.replace("a + term * dx","a - term * dx")
    (folder / "main.mec").write_text(source)
    inputs = {name: {"u64": value} for name, value in dict(point=1, start=1, end=9).items()}
    for name in ("sx", "sy", "scale"):
        inputs[name] = 1.0
    for name in ("xs", "ys"):
        inputs[name] = dict(shape=[1,8], element="f64", values=[0.0]*8)
    if variant == 'shorter':
        inputs["ys"] = dict(shape=[1,5],element="f64",values=[0.0]*5)
    inputs["keys"] = dict(shape=[1,32],element="u64",values=list(range(8))*4)
    write(folder / "inputs.json", inputs)
    command = "emit-compact" if form == "original" else "emit-compact-decoded"
    result = json.loads(run([driver, "main.mec", "inputs.json", "0", command+"=entry.o"], folder, "compile"))
    assert result["status"] == "ok", result
    metadata = read(folder / "entry.metadata.json")
    runs = metadata.get("ordered_float_range_folds", [])
    assert len(runs) == int(selected), (variant, form, runs)
    if selected:
        expected={'shorter':5,'overlap':7,'parallel':7,'too_long':None,'dynamic':None,'external':None}.get(variant,8)
        assert runs[0].get('entry_checked_rows')==expected,(new,variant,runs)
        assert runs[0]['key_extent']==(5 if variant=='shorter' else 8)
        assert runs[0]["streams"] == 3 and runs[0]["indexed_stride"] == 4 and runs[0]["accumulators"] == 2
    assert metadata["concrete_heap_context"] and metadata["output_words"] == 9
    code = HARNESS.replace("SYMBOL", metadata["symbol"]).replace("INPUT_WORDS", str(metadata["input_words"]))
    if pair=='add': code=code.replace("b = b - term * dy","b = b + term * dy")
    if pair=='sub': code=code.replace("a = a + term * dx","a = a - term * dx")
    if variant == 'parallel':
        code = code.replace('let dy = y1 - y0;', 'let dy = (y1 - y0) + get(&xs,xl,q)?;')
    if limit is not None:
        code=code.replace('packet[END] = end;', f'packet[END] = end; let end = {limit}u64;')
    code = code.replace("Y_SHIFT", str(int(variant == "shifted")))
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
        a = probe(before, form, variant, out / label / "before", False,pair)
        b = probe(candidate, form, variant, out / label / "after", True,pair)
        if a != b:
            mismatch = next(((i, x, y) for i,(x,y) in enumerate(zip(a,b)) if x != y), None)
            raise AssertionError((label,len(a),len(b),mismatch))
        before_obj=(out/label/'before'/'entry.o').read_bytes()
        changed=before_obj!=(out/label/'after'/'entry.o').read_bytes()
        if variant=='shifted':assert not changed,(variant,form,pair)
        print(label,len(b),"identical outcomes",changed,flush=True)
        return label,len(b)
    cases = [(v,f,pair) for pair in ("add","sub","mixed") for v in ("plain","external","shifted","parallel","shorter","overlap","dynamic","too_long") for f in ("original","decoded")]
    with ThreadPoolExecutor(max_workers=3) as pool:
        write(out / "results.json", dict(pool.map(check,cases)))


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for name in ("baseline","candidate","out"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    verify(args.baseline.resolve(), args.candidate.resolve(), args.out.resolve())
