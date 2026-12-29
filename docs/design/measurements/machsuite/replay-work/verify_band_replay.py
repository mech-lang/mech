"""Compare failures and retries on the linked integer window programs at both ranks."""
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

fn stencil_call(heap: &mut Heap<'_>, label: &str, input: &[u64; INPUT_WORDS]) -> (u64, usize) {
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
            let Output::Matrix(offset, rows, cols, Element::I64) = *leaf else { unreachable!() };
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

fn stencil_probe() {
    let mut heap = Heap::new();
    let stock = Bindings::new();
    let (status,attempts) = stencil_call(&mut heap,"stock",&stock.input);
    assert_eq!(status,0);
    assert!(attempts > 0);
    for (port, &(slot, rows, cols, _)) in MATRICES.iter().enumerate() {
        assert_eq!(rows,1);
        for length in [0,1,cols/2,cols-1] {
            let mut packet = stock.input;
            packet[slot + 1] = length as u64;
            packet[slot + 4] = length as u64;
            let status = stencil_call(&mut heap,&format!("short {port} {length}"),&packet).0;
            assert_ne!(status,0);
        }
        for at in [0,cols as usize/2,cols as usize-1] {
            for signed in [i64::MIN,-2147483649,-2147483648,-30000,-1,0,30000,2147483647,2147483648,i64::MAX] {
                let mut changed = Bindings::new();
                changed.arrays[port][at] = signed as u64;
                let _ = stencil_call(&mut heap,&format!("cell {port} {at} {signed}"),&changed.input);
            }
        }
    }
    for (port, &(_, _, cols, _)) in MATRICES.iter().enumerate() {
        if cols<64 {continue;}
        for (i,at) in [15,16,31,32,cols as usize/2+1,cols as usize-2].into_iter().enumerate() {
            let mut changed = Bindings::new();
            changed.arrays[port][at] = [i64::MIN, i64::MAX, -2147483649, 2147483648, -2147483648, 2147483647][i] as u64;
            let _ = stencil_call(&mut heap,&format!("boundary {port} {at}"),&changed.input);
        }
    }
    let mut all_zero = Bindings::new();
    for cells in &mut all_zero.arrays { cells.fill(0); }
    assert_eq!(stencil_call(&mut heap,"zeros",&all_zero.input).0,0);
    let mut overflow = Bindings::new();
    for cells in &mut overflow.arrays { cells.fill(i64::MAX as u64); }
    assert_ne!(stencil_call(&mut heap,"overflow",&overflow.input).0,0);
    assert_eq!(stencil_call(&mut heap,"recovered",&stock.input).0,0);
    for deny in 1..=attempts {
        DENY_AT.store(deny,SeqCst);
        let (_,attempts) = stencil_call(&mut heap,&format!("denied {deny}"),&stock.input);
        assert!(attempts >= deny);
        DENY_AT.store(0,SeqCst);
        assert_eq!(stencil_call(&mut heap,&format!("recovered {deny}"),&stock.input).0,0);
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
    (target / "entry.rs").write_text(entry.replace(anchor, anchor+"\n    stencil_probe();\n    return;") + PROBE)
    run(read(source / "entry-link.json"), target, "link")
    output = run(["./mech-entry"], target, "probe")
    (target / "probe.stdout").write_text(output)
    return output


def verify(baseline, candidate, out):
    def compare(task):
        kernel, size, form = task
        source = Path(kernel) / size / form
        target = out / kernel / size / form
        a = probe(baseline / source, target / "before")
        b = probe(candidate / source, target / "after")
        def rows(buf):
            lines=[line for line in buf.splitlines() if line.startswith(("case ","output ["))]
            assert len(lines)%2==0
            pairs={}
            for head,payload in zip(lines[0::2],lines[1::2]):
                assert head.startswith('case ') and payload.startswith('output ')
                tag,err,origin,alloc,requests,copied=head[5:].rsplit(' ',5)
                if tag in pairs:
                    duplicate=2
                    while tag+' duplicate '+str(duplicate) in pairs:duplicate+=1
                    tag=tag+' duplicate '+str(duplicate)
                pairs[tag]=(int(err),int(origin),int(alloc),int(requests),int(copied),payload)
            return pairs
        old,new=map(rows,[a,b])
        before,after=old['stock'],new['stock']
        assert before[0]==after[0]==0
        changed=(baseline/source/"entry.o").read_bytes()!=(candidate/source/"entry.o").read_bytes()
        assert before[2] in [1,2] and after[2]==(2 if changed else before[2]), (source,before[:5],after[:5])
        if not changed: assert a==b
        assert before[3]-after[3]==before[2]-after[2]
        old,new=new,old
        before,after=after,before
        removed={'denied 2','recovered 2'} if before[2]>after[2] else set()
        assert new.keys()==old.keys()-removed
        for tag,(err,origin,nreq,requests,copied,payload) in new.items():
            prior=old[tag]
            assert (err,origin,copied,payload)==(prior[0],prior[1],prior[4],prior[5]), (source,tag,prior[:5],new[tag][:5])
            assert 0<=prior[2]-nreq<=1 and prior[3]-requests==prior[2]-nreq,(source,tag,prior[:5],new[tag][:5])
        if removed:
            assert old['denied 2'][0]==old['recovered 2'][0]==0
            assert old['denied 2'][5]==old['recovered 2'][5]==new['stock'][5]
        print(kernel,size,form,len(new),"matched cases, payload requests",after[3],before[3],flush=True)
        return f"{kernel}/{size}/{form}",dict(matched=len(new),before=after[:5],after=before[:5],added=sorted(removed))

    tasks=[(k,s,f) for k in ("stencil2d","stencil3d") for s in ("small","stock","large") for f in ("original","decoded")]
    with ThreadPoolExecutor(max_workers=3) as pool:
        write(out / "results.json",dict(pool.map(compare,tasks)))


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for name in ("baseline","candidate","out"):
        cli.add_argument(name,type=Path)
    args=cli.parse_args()
    verify(args.baseline.resolve(),args.candidate.resolve(),args.out.resolve())
