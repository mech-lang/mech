"""Compare failures and retries on the exact linked MD Grid programs."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import shutil

from recover_workers import read, run, write
from verify_range_replay import INJECT

PROBE = r"""
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
static DENY_AT: AtomicUsize = AtomicUsize::new(0);
static ALLOCATION: AtomicUsize = AtomicUsize::new(0);

fn grid_call(heap: &mut Heap<'_>, label: &str, input: &[u64; INPUT_WORDS]) -> (u64, usize) {
    ALLOCATION.store(0, SeqCst);
    let mut output = [u64::MAX; OUTPUT_WORDS];
    let requests = heap.counters.payload_requests;
    let copied = heap.counters.initialized_bytes_copied;
    let result = unsafe { active_entry((heap as *mut Heap).cast(), input.as_ptr(), output.as_mut_ptr()) };
    let attempts = ALLOCATION.load(SeqCst);
    let mut payload = Vec::new();
    if result.status == 0 {
        if label == "stock" { inspect(&output, EXPECTED); }
        for leaf in OUTPUTS {
            let Output::Matrix(offset, rows, cols, Element::F64) = *leaf else { unreachable!() };
            let [ptr, length, capacity, r, c, owner] = View::try_from(&output[offset..offset + 6]).unwrap();
            assert_eq!((r,c,length), (rows as u64,cols as u64,(rows*cols) as u64));
            assert!(ptr != 0 && owner != 0 && capacity >= length);
            payload.extend_from_slice(unsafe { std::slice::from_raw_parts(ptr as *const u64,length as usize) });
        }
    } else {
        assert_eq!(output,[u64::MAX;OUTPUT_WORDS]);
    }
    println!("case {label} {} {} {attempts} {} {}", result.status, result.origin,
             heap.counters.payload_requests - requests, heap.counters.initialized_bytes_copied - copied);
    println!("output {payload:?}");
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes,0);
    (result.status, attempts)
}

fn grid_probe() {
    let mut heap = Heap::new();
    let stock = Bindings::new();
    let (status,attempts) = grid_call(&mut heap,"stock",&stock.input);
    assert_eq!(status,0);
    assert!(attempts > 0);
    for (port, &(slot, rows, cols, _)) in MATRICES.iter().enumerate() {
        assert_eq!(cols,1);
        for length in [0,1,rows/2,rows-1] {
            let mut packet = stock.input;
            packet[slot + 1] = length as u64;
            packet[slot + 3] = length as u64;
            let _ = grid_call(&mut heap,&format!("short {port} {length}"),&packet);
        }
    }
    let occupancy_port = MATRICES.iter().enumerate().min_by_key(|(_,(_,r,_,_))| *r).unwrap().0;
    for population in [0,2,u64::MAX] {
        let mut data = Bindings::new();
        data.arrays[occupancy_port].fill(population);
        let status = grid_call(&mut heap,&format!("population {population}"),&data.input).0;
        assert_eq!(status == 0,population != u64::MAX);
    }
    let len = stock.arrays[occupancy_port].len();
    for slot in [0,len/2,len-1] {
        let mut data = Bindings::new();
        data.arrays[occupancy_port][slot] = u64::MAX;
        assert_ne!(grid_call(&mut heap,&format!("bad count {slot}"),&data.input).0,0);
    }
    for port in 0..MATRICES.len() {
        let (slot, _, _, _) = MATRICES[port];
        let contents = &stock.arrays[port];
        let mut owned = [0;6];
        assert_eq!(unsafe { compact_runtime::mech_compact_allocate(
            &mut heap, contents.len() as u64, 8, 8, 0, owned.as_mut_ptr()) }, 0);
        unsafe { std::ptr::copy_nonoverlapping(contents.as_ptr(), owned[0] as *mut u64, contents.len()) };
        let mut packet = stock.input;
        packet[slot] = owned[0];
        packet[slot+5] = owned[5];
        assert_eq!(grid_call(&mut heap,&format!("owned input {port}"),&packet).0,0);
    }
    assert_eq!(grid_call(&mut heap,"after input changes",&stock.input).0,0);
    {
        let mut exceptional = Bindings::new();
        let slot = (0..MATRICES.len()).find(|&p| p != occupancy_port).unwrap();
        exceptional.arrays[slot][0] = 0x7ff0_0000_0000_0013;
        exceptional.arrays[slot][1] = 0xfff8_0000_0000_0017;
        exceptional.arrays[slot][2] = f64::INFINITY.to_bits();
        exceptional.arrays[slot][3] = (-0.0f64).to_bits();
        assert_eq!(grid_call(&mut heap,"nonfinite repeated points",&exceptional.input).0,0);
    }
    {
        let mut oversized = Bindings::new();
        let tables = oversized.arrays[occupancy_port].len();
        let stream = oversized.arrays.iter().map(|array| array.len()).max().unwrap();
        let width = stream / tables;
        let counts = &mut oversized.arrays[occupancy_port];
        for loc in [0,1,2,3] {
            counts[loc] = (stream - loc * width) as u64;
        }
        assert_eq!(grid_call(&mut heap,"valid oversized repeated ranges",&oversized.input).0,0);
    }
    for (left, right) in [(2,4),(2,5),(2,6),(2,7),(2,8),(4,4),(8,7),(8,8),(8,9),(9,9)] {
        for equal_x in [false, true] {
            let mut data = Bindings::new();
            let counts = &mut data.arrays[occupancy_port];
            counts.fill(0);
            counts[0] = left;
            counts[1] = right;
            // A common first coordinate forces the entire grouped
            // predicate to resume at the exact unchanged sums.
            if equal_x {
                let first = (0..MATRICES.len()).find(|&p| p != occupancy_port).unwrap();
                data.arrays[first].fill((-0.0f64).to_bits());
            }
            let name = format!("batch boundary {left} {right} {equal_x}");
            assert_eq!(grid_call(&mut heap,&name,&data.input).0,0);
        }
    }
    let mut same = Bindings::new();
    for (port, cells) in same.arrays.iter_mut().enumerate() {
        if port != occupancy_port { cells.fill((-0.0f64).to_bits()); }
    }
    assert_eq!(grid_call(&mut heap,"coincident points",&same.input).0,0);
    for deny in 1..=attempts {
        DENY_AT.store(deny,SeqCst);
        let (_,attempts) = grid_call(&mut heap,&format!("denied {deny}"),&stock.input);
        assert!(attempts >= deny);
        DENY_AT.store(0,SeqCst);
        assert_eq!(grid_call(&mut heap,&format!("recovered {deny}"),&stock.input).0,0);
    }
}
"""


def probe(source, target):
    target.mkdir(parents=True)
    for name in ("entry.o", "packets.rs"):
        shutil.copyfile(source / name, target / name)
    shutil.copytree(source / "compact_runtime", target / "compact_runtime")
    runtime = target / "compact_runtime/mod.rs"
    code = runtime.read_text()
    at = code.index("        if stride == 0 || alignment == 0", code.index("fn allocate_numeric_scratch<"))
    runtime.write_text(code[:at] + INJECT + code[at:])
    entry = (source / "entry.rs").read_text()
    anchor = '#[cfg(not(any(workspace_graph, automatic_storage)))]\nfn main() {'
    assert entry.count(anchor) == 1
    (target / "entry.rs").write_text(entry.replace(anchor, anchor+"\n    grid_probe();\n    return;") + PROBE)
    run(read(source / "entry-link.json"), target, "link")
    output = run(["./mech-entry"], target, "probe")
    (target / "probe.stdout").write_text(output)
    return output


def verify(baseline, candidate, out):
    def compare(task):
        size, form = task
        source = Path("md-grid") / size / form
        target = out / size / form
        a = probe(baseline / source, target / "before")
        b = probe(candidate / source, target / "after")
        if a != b:
            mismatch = next(((i,x[:250],y[:250]) for i,(x,y) in enumerate(zip(a.splitlines(),b.splitlines())) if x != y), None)
            raise AssertionError((size,form,mismatch))
        cases = [line for line in b.splitlines() if line.startswith("case ")]
        print(size,form,len(cases),"identical native outcomes",flush=True)
        return f"{size}/{form}",len(cases)

    tasks=[(s,f) for s in ("small","stock","large") for f in ("original","decoded")]
    with ThreadPoolExecutor(max_workers=3) as pool:
        write(out / "results.json",dict(pool.map(compare,tasks)))


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for name in ("baseline","candidate","out"):
        cli.add_argument(name,type=Path)
    args=cli.parse_args()
    verify(args.baseline.resolve(),args.candidate.resolve(),args.out.resolve())
