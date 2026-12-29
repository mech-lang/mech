"""Compare reached tail transitions, owner lifetimes, and failure origins."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parent

WORKER = r'''
static DENY_AT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static ALLOCATION: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn run_tail_case(
    label: &str, heap: &mut Heap<'_>, packet: &[u64; INPUT_WORDS],
    expected: Option<&[u64]>,
) -> u64 {
    use std::sync::atomic::Ordering::SeqCst;
    ALLOCATION.store(0, SeqCst);
    let mut out = [u64::MAX; OUTPUT_WORDS];
    let requests = heap.counters.payload_requests;
    let copied = heap.counters.initialized_bytes_copied;
    // Caller inputs stay alive and all backing belongs to this invocation.
    let status = unsafe { active_entry((heap as *mut Heap).cast(), packet.as_ptr(), out.as_mut_ptr()) };
    let attempts = ALLOCATION.load(SeqCst);
    if status.status == 0 {
        let [data, length, capacity, rows, columns, owner] = out;
        assert_eq!(rows.checked_mul(columns), Some(length));
        assert!(capacity >= length && owner != 0);
        let actual = unsafe { slice::from_raw_parts(data as *const u64, length as usize) };
        assert_eq!(actual, expected.expect("the checked failure should not publish"));
    } else {
        assert!(expected.is_none() || label.starts_with("deny "));
        assert_eq!(out, [u64::MAX; OUTPUT_WORDS]);
    }
    println!("{label} {} {} {} {} {} {}",
        status.status, status.origin, attempts, heap.counters.payload_requests - requests,
        heap.counters.initialized_bytes_copied - copied, heap.counters.live_payload_bytes);
    status.status
}

fn literal_tail_probe() {
    use std::sync::atomic::Ordering::SeqCst;
    use compact_runtime::mech_compact_allocate;
    let mut heap = Heap::new();
    let original = Bindings::new();
    let offset = MATRICES[0].0;
    let count = original.arrays[0].len() as u64;
    let expected: Vec<_> = EXPECTED.iter().map(|&x| f64::from_bits(x) as i64 as u64).collect();
    assert_eq!(run_tail_case("stock", &mut heap, &original.input, Some(&expected)), 0);
    let allocation_count = ALLOCATION.load(SeqCst);
    assert!(allocation_count >= 16);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);

    let mut owned_packet = original.input;
    let mut view = [0; 6];
    assert_eq!(unsafe { mech_compact_allocate(&mut heap, count, 8, 8, 0, view.as_mut_ptr()) }, 0);
    unsafe {
        std::ptr::copy_nonoverlapping(original.arrays[0].as_ptr(), view[0] as *mut u64, count as usize);
    }
    owned_packet[offset..offset + 6].copy_from_slice(&[view[0], count, count, 1, count, view[5]]);
    assert_eq!(run_tail_case("owned", &mut heap, &owned_packet, Some(&expected)), 0);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);

    let mut overlap = Bindings::new();
    let pattern = [i32::MIN, 17, -17, i32::MAX, -1, 0, 0, -1, 17];
    for (i, word) in overlap.arrays[0].iter_mut().enumerate() {
        *word = pattern[i % pattern.len()] as i64 as u64;
    }
    let mut signed_expected = overlap.arrays[0].clone();
    signed_expected.sort_by_key(|word| *word as u32);
    assert_eq!(run_tail_case("signed repeated keys", &mut heap, &overlap.input, Some(&signed_expected)), 0);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);


    let mut negative = Bindings::new();
    negative.arrays[0][0] = i64::MIN as u64;
    assert_ne!(run_tail_case("signed conversion underflow", &mut heap, &negative.input, None), 0);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
    assert_eq!(run_tail_case("retry after signed conversion", &mut heap, &original.input, Some(&expected)), 0);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);

    overlap.input[offset + 1] = count / 2;
    overlap.input[offset + 4] = count / 2;
    assert_ne!(run_tail_case("short span", &mut heap, &overlap.input, None), 0);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);

    for at in 1..=allocation_count {
        DENY_AT.store(at, SeqCst);
        run_tail_case(&format!("deny {at}"), &mut heap, &original.input, Some(&expected));
        assert!(ALLOCATION.load(SeqCst) >= at);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
        DENY_AT.store(0, SeqCst);
        assert_eq!(run_tail_case(&format!("recover {at}"), &mut heap, &original.input, Some(&expected)), 0);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }
}
'''

INJECT = '''
        use std::sync::atomic::Ordering::SeqCst;
        let allocation = crate::ALLOCATION.fetch_add(1, SeqCst) + 1;
        if allocation == crate::DENY_AT.load(SeqCst) {
            return Err(ALLOCATION);
        }
'''


def run(where, size, form, role, out, benchmark="radix", worker=WORKER):
    source = where / benchmark / size / form
    target = out / size / form / role
    target.mkdir(parents=True)
    for file in ("entry.o", "packets.rs"):
        shutil.copy2(source / file, target)
    shutil.copytree(source / "compact_runtime", target / "compact_runtime")
    runtime = target / "compact_runtime/mod.rs"
    code = runtime.read_text()
    site = code.index(
        "        if stride == 0 || alignment == 0", code.index("fn allocate_numeric_scratch<")
    )
    runtime.write_text(code[:site] + INJECT + code[site:])
    text = (source / "entry.rs").read_text()
    anchor = "    let measure = std::env::args()"
    assert text.count(anchor) == 1
    text = text.replace(anchor, "    literal_tail_probe();\n    return;\n" + anchor)
    (target / "entry.rs").write_text(text + worker)
    link = json.loads((source / "entry-link.json").read_bytes())
    build = subprocess.run(link, cwd=target, capture_output=True, check=False)
    (target / "compile.stderr").write_bytes(build.stderr)
    build.check_returncode()
    execution = subprocess.run(["./mech-entry"], cwd=target, capture_output=True, check=False)
    (target / "run.stderr").write_bytes(execution.stderr)
    (target / "run.stdout").write_bytes(execution.stdout)
    execution.check_returncode()
    return execution.stdout.decode().splitlines()


def audit(case, baseline, candidate, out):
    size, form = case
    before = run(baseline, size, form, "before", out)
    after = run(candidate, size, form, "after", out)
    assert before == after, (size, form, [(a, b) for a, b in zip(before, after) if a != b][:6])
    print(size, form, len(after), "reached cases match", flush=True)
    return "/".join(case), after


if __name__ == "__main__":
    baseline, candidate, out = [ROOT / a for a in sys.argv[1:]]
    cases = [(size, form) for size in ("small", "stock", "large")
             for form in ("original", "decoded")
             if (candidate / "radix" / size / form / "entry.o").is_file()]
    assert cases
    with ThreadPoolExecutor(max_workers=2) as pool:
        result = dict(pool.map(lambda case: audit(case, baseline, candidate, out), cases))
    (out / "results.json").write_text(json.dumps(result, indent=2) + "\n")
