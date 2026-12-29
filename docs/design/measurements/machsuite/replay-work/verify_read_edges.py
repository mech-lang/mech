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
        let mut owners = Vec::new();
        for leaf in OUTPUTS {
            let Output::Matrix(offset, rows, cols, Element::F64) = *leaf else { unreachable!() };
            let [ptr, length, capacity, r, c, owner] = View::try_from(&output[offset..offset + 6]).unwrap();
            assert_eq!((r,c,length), (rows as u64,cols as u64,(rows*cols) as u64));
            assert!(ptr != 0 && owner != 0 && capacity >= length);
            owners.push(owner);
            payload.extend_from_slice(unsafe { std::slice::from_raw_parts(ptr as *const u64,length as usize) });
        }
        // Successful results must own exactly the returned references,
        // including multiple array descriptors sharing the all-zero backing.
        for &addr in &owners {
            let references=unsafe { (*(addr as *const compact_runtime::Owner)).references };
            let count=owners.iter().filter(|&&x|x==addr).count() as u64;
            assert_eq!(references,count,"extra or missing returned claim {label}");
        }
        for addr in owners {
            let status=unsafe { compact_runtime::mech_compact_release_owner(heap,addr as *mut compact_runtime::Owner) };
            assert_eq!(status,0);
        }
        assert_eq!(heap.counters.live_payload_bytes,0,"unpublished owner {label}");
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
    let (offset,rows,_,_)=MATRICES[occupancy_port];
    let mut zeros=Bindings::new();
    zeros.arrays[occupancy_port].fill(0);
    for len in [0,1,rows/2,rows-1] {
        // Zero populations keep the checked read on the outer guard path.
        let mut short=zeros.input;
        short[offset+1]=len as u64;
        short[offset+3]=len as u64;
        let result=grid_call(&mut heap,&format!("guard-short-{len}"),&short).0;
        assert_ne!(result,0);
        assert_eq!(grid_call(&mut heap,"guard-retry",&zeros.input).0,0);
    }
    for phase in 0..12 {
        let mut data=Bindings::new();
        for (i,word) in data.arrays[occupancy_port].iter_mut().enumerate() {
            *word=if (i+phase)%4==0 {1+(phase%3) as u64} else {0};
        }
        assert_eq!(grid_call(&mut heap,&format!("mixed-{phase}"),&data.input).0,0);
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
