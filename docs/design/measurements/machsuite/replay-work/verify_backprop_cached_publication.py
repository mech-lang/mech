"""Compare actual Backprop output words, payload accounting and exact failures."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import shutil

from recover_workers import read, run, write
from verify_range_replay import INJECT

PROBE = r"""
static DENY_AT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static ALLOCATION: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn reached(heap: &mut Heap<'_>, packet: &[u64; INPUT_WORDS], label: &str,
           deny: usize, reference: &mut Option<Vec<u64>>) -> (u64, usize) {
    use std::sync::atomic::Ordering::SeqCst;
    ALLOCATION.store(0, SeqCst);
    DENY_AT.store(deny, SeqCst);
    let mut output = [u64::MAX; OUTPUT_WORDS];
    let requests = heap.counters.payload_requests;
    let payload = heap.counters.requested_payload_bytes;
    let copied = heap.counters.initialized_bytes_copied;
    let zeroed = heap.counters.zeroed_bytes;
    let status = unsafe { active_entry((heap as *mut Heap).cast(), packet.as_ptr(), output.as_mut_ptr()) };
    let attempts = ALLOCATION.load(SeqCst);
    println!("{label} {} {} {attempts} {} {} {} {} {}", status.status, status.origin,
        heap.counters.payload_requests - requests, heap.counters.requested_payload_bytes - payload,
        heap.counters.initialized_bytes_copied - copied, heap.counters.zeroed_bytes - zeroed,
        heap.counters.live_payload_bytes);
    if status.status == 0 {
        let mut words = vec![];
        for leaf in OUTPUTS {
            let Output::Matrix(offset, rows, columns, Element::F64) = *leaf else {
                panic!("unexpected terminal layout");
            };
            let [data, length, capacity, r, c, owner] =
                View::try_from(&output[offset..offset+6]).unwrap();
            assert_eq!((r, c), (rows as u64, columns as u64));
            assert_eq!(r.checked_mul(c), Some(length));
            assert!(data != 0 && capacity >= length && owner != 0);
            words.extend(unsafe { slice::from_raw_parts(data as *const u64, length as usize) });
        }
        if let Some(expected) = reference {
            assert_eq!(words, *expected);
        } else {
            for word in &words { println!("word {word:016x}"); }
            *reference = Some(words);
        }
    } else {
        assert_eq!(output, [u64::MAX; OUTPUT_WORDS]);
    }
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
    if std::env::args().len() == 2 { heap.reset_workspace().unwrap(); }
    (status.status, attempts)
}

fn probe() {
    let bindings = Bindings::new();
    let bounded = std::env::args().len() == 2;
    let mut pool=vec![std::mem::MaybeUninit::<u64>::uninit(); 6*1024*1024];
    let mut slots:Vec<compact_runtime::WorkspaceSlot>=(0..16000).map(|_|Default::default()).collect();
    let requirements=compact_runtime::WorkspaceRequirements::from_limits(pool.len()*8,slots.len(),8).unwrap();
    let mut work=compact_runtime::Workspace::new(requirements,&mut pool,&mut slots).unwrap();
    let mut owner_storage = OwnerStorage::default();
    let mut heap = if bounded {
        Heap::with_workspace(&mut work).unwrap()
    } else {
        Heap::with_owner_storage(&mut owner_storage)
    };
    let mut reference = None;
    let (status, count) = reached(&mut heap, &bindings.input, "stock", 0, &mut reference);
    assert_eq!(status, 0);
    assert!(count > 64);
    for deny in [1, 2, 9, 32, 64, count / 2, count - 1, count] {
        reached(&mut heap, &bindings.input, &format!("deny {deny}"), deny, &mut reference);
        assert_eq!(reached(&mut heap, &bindings.input, &format!("retry {deny}"), 0, &mut reference).0, 0);
    }
    let mut short = bindings.input;
    short[TARGETS + 1] -= 1;
    assert_ne!(reached(&mut heap, &short, "short targets", 0, &mut reference).0, 0);
    assert_eq!(reached(&mut heap, &bindings.input, "final recovery", 0, &mut reference).0, 0);
}
"""


def replay(original, folder):
    folder.mkdir(parents=True)
    for file in ("entry.o", "packets.rs"):
        shutil.copyfile(original / file, folder / file)
    shutil.copytree(original / "compact_runtime", folder / "compact_runtime")
    runtime = folder / "compact_runtime/mod.rs"
    text = runtime.read_text()
    offset = text.index("        if stride == 0 || alignment == 0", text.index("fn allocate_numeric_scratch<"))
    runtime.write_text(text[:offset] + INJECT + text[offset:])
    metadata = read(original / "entry.metadata.json")
    target, = [port["input_offset"] for port in metadata["inputs"]
               if port["name"] == "mech-source-input-" + b"targets".hex()]
    source = (original / "entry.rs").read_text()
    anchor = "#[cfg(not(any(workspace_graph, automatic_storage)))]\nfn main() {"
    assert source.count(anchor) == 1
    (folder / "entry.rs").write_text(source.replace(anchor, anchor + "\n    probe();\n    return;") +
                                    PROBE.replace("TARGETS", str(target)))
    run(read(original / "entry-link.json"), folder, "link")
    bounded = run(["./mech-entry","bounded"], folder, "bounded")
    (folder / "bounded.stdout").write_text(bounded)
    stdout = run(["./mech-entry"], folder, "run")
    (folder / "probe.stdout").write_text(stdout)
    return stdout,bounded


def verify(baseline, candidate, out):
    def check(case):
        size, form = case
        key = Path("backprop") / size / form
        a = replay(baseline / key, out / size / form / "A")
        b = replay(candidate / key, out / size / form / "B")
        assert a[1]==b[1],(case,'workspace',next(((x,y) for x,y in zip(a[1].splitlines(),b[1].splitlines()) if x!=y),None))
        def inspect(raw):
            words=[line for line in raw.splitlines() if line.startswith('word ')]
            checks=[line for line in raw.splitlines() if not line.startswith('word ')]
            assert len(words)==5251 and len(checks)==19
            assert all(line.split()[-8]=='0' for line in checks if line.startswith(('retry ','stock ','final ')))
            fail=next(line for line in checks if line.startswith('short targets'))
            assert int(fail.split()[-8])
            return words,checks,tuple(fail.split()[-8:-6])
        orig,trial,bounded=map(inspect,[a[0],b[0],a[1]])
        assert orig[1] == trial[1], (case, 'automatic owner storage logical requests')
        assert orig[0]==trial[0]==bounded[0] and orig[2]==trial[2]==bounded[2]
        assert all(x.split()[-8] in ['0','103426'] for q in [orig,trial,bounded] for x in q[1] if x.startswith('deny ')),case
        stock=[[int(i) for i in x[1][0].split()[1:]] for x in [orig,trial,bounded]]
        print(size,form,'stock automatic and bounded',stock,flush=True)
        return '/'.join(case),dict(stock=stock,automatic_before=orig[1],automatic_after=trial[1],workspace=bounded[1])

    cases = [(size, form) for size in ("small", "stock", "large") for form in ("original", "decoded")]
    with ThreadPoolExecutor(max_workers=3) as pool:
        write(out / "results.json", dict(pool.map(check, cases)))


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for key in ("baseline", "candidate", "out"):
        cli.add_argument(key, type=Path)
    args = cli.parse_args()
    verify(args.baseline.resolve(), args.candidate.resolve(), args.out.resolve())
