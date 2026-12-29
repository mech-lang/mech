"""Compare alignment outputs and reached failures on the linked native objects."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import shutil

from recover_workers import read, run, write
from verify_range_replay import INJECT

PROBE = r'''
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
static DENY_AT: AtomicUsize = AtomicUsize::new(0);
static ALLOCATION: AtomicUsize = AtomicUsize::new(0);

fn coordinate_call(heap: &mut Heap<'_>, label: &str, input: &[u64; INPUT_WORDS]) -> (u64, usize) {
    ALLOCATION.store(0, SeqCst);
    let mut out = [u64::MAX; OUTPUT_WORDS];
    let requests = heap.counters.payload_requests;
    let copies = heap.counters.initialized_bytes_copied;
    let status = unsafe { active_entry((heap as *mut Heap).cast(), input.as_ptr(), out.as_mut_ptr()) };
    let attempts = ALLOCATION.load(SeqCst);
    println!(
        "case {label} {} {} {attempts} {} {}",
        status.status, status.origin, heap.counters.payload_requests - requests,
        heap.counters.initialized_bytes_copied - copies
    );
    if status.status == 0 {
        let mut bytes = Vec::new();
        for leaf in OUTPUTS {
            let Output::Matrix(base, rows, cols, Element::U8) = *leaf else {
                panic!("alignment output changed type");
            };
            let [data, length, capacity, r, c, owner] = View::try_from(&out[base..base + 6]).unwrap();
            assert_eq!((r, c, length), (rows as u64, cols as u64, (rows * cols) as u64));
            assert!(length <= capacity && owner != 0 && data != 0);
            bytes.extend_from_slice(unsafe { slice::from_raw_parts(data as *const u8, length as usize) });
        }
        if label == "stock" {
            let expected: Vec<u8> = EXPECTED.iter().map(|word| f64::from_bits(*word) as u8).collect();
            assert_eq!(bytes, expected);
        }
        println!("bytes {bytes:?}");
    } else {
        assert_eq!(out, [u64::MAX; OUTPUT_WORDS]);
    }
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
    (status.status, attempts)
}

fn coordinate_probe() {
    let mut heap = Heap::new();
    let stock = Bindings::new();
    let (status, attempts) = coordinate_call(&mut heap, "stock", &stock.input);
    assert_eq!(status, 0);
    assert!(attempts > 0);
    for (array, &(slot, rows, columns, _)) in MATRICES.iter().enumerate() {
        assert_eq!(columns, 1);
        for length in [0, rows / 2, rows - 1] {
            let mut packet = stock.input;
            packet[slot + 1] = length as u64;
            packet[slot + 3] = length as u64;
            assert_ne!(coordinate_call(&mut heap, &format!("short {array} {length}"), &packet).0, 0);
        }
    }
    for mismatch in [false, true] {
        let mut data = Bindings::new();
        for (array, words) in data.arrays.iter_mut().enumerate() {
            let base = if mismatch && array == 1 { b'C' } else { b'A' };
            words.fill(u64::from_ne_bytes([base; 8]));
        }
        assert_eq!(coordinate_call(&mut heap, &format!("mismatch {mismatch}"), &data.input).0, 0);
    }
    for at in 1..=attempts {
        DENY_AT.store(at, SeqCst);
        assert!(coordinate_call(&mut heap, &format!("deny {at}"), &stock.input).1 >= at);
        DENY_AT.store(0, SeqCst);
        assert_eq!(coordinate_call(&mut heap, &format!("recover {at}"), &stock.input).0, 0);
    }
}
'''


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
    entry = entry.replace(anchor, anchor + "\n    coordinate_probe();\n    return;")
    (target / "entry.rs").write_text(entry + "\n" + PROBE)
    run(read(source / "entry-link.json"), target, "link")
    output = run(["./mech-entry"], target, "probe")
    (target / "probe.stdout").write_text(output)
    return output


def verify(before, after, destination):
    def compare(task):
        size, form = task
        entry = Path("nw") / size / form
        left = probe(before / entry, destination / size / form / "baseline")
        right = probe(after / entry, destination / size / form / "candidate")
        assert left == right, (size, form)
        cases = [line for line in right.splitlines() if line.startswith("case ")]
        print(size, form, len(cases), "exact outcomes", flush=True)
        return f"{size}/{form}", cases

    cases = [(size, form) for size in ("small", "stock", "large") for form in ("original", "decoded")]
    with ThreadPoolExecutor(max_workers=3) as pool:
        results = dict(pool.map(compare, cases))
    write(destination / "results.json", results)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for path in ("before", "after", "destination"):
        cli.add_argument(path, type=Path)
    verify(*(path.resolve() for path in vars(cli.parse_args()).values()))
