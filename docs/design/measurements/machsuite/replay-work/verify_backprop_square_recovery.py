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
    (status.status, attempts)
}

fn probe() {
    let bindings = Bindings::new();
    let mut heap = Heap::new();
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
    stdout = run(["./mech-entry"], folder, "run")
    (folder / "probe.stdout").write_text(stdout)
    return stdout


def verify(baseline, candidate, out):
    def check(case):
        size, form = case
        key = Path("backprop") / size / form
        a = replay(baseline / key, out / size / form / "A")
        b = replay(candidate / key, out / size / form / "B")
        assert a == b, case
        summary = [row for row in a.splitlines() if not row.startswith("word ")]
        print(size, form, len(summary), "matching cases", flush=True)
        return "/".join(case), summary

    cases = [(size, form) for size in ("small", "stock", "large") for form in ("original", "decoded")]
    with ThreadPoolExecutor(max_workers=3) as pool:
        write(out / "results.json", dict(pool.map(check, cases)))


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for key in ("baseline", "candidate", "out"):
        cli.add_argument(key, type=Path)
    args = cli.parse_args()
    verify(args.baseline.resolve(), args.candidate.resolve(), args.out.resolve())
