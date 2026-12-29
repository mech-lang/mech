"""Compare grouped adds over partial blocks, checked failures and owner aliases."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shutil

from recover_workers import REPOSITORY, read, run, write
from verify_range_replay import INJECT

SOURCE = """#GroupAdd(data<[u64]:1,12>, bias<[u64]:1,4>, carried<[u64]:1,12>, spare<[u64]:1,3>, start<u64>, mode<u64>) => <([u64]:1,12, [u64]:1,12, [u64]:1,3)>
  | :Start
  | :Add(data<[u64]:1,12>, bias<[u64]:1,4>, carried<[u64]:1,12>, spare<[u64]:1,3>, i<u64>)
  | :Done(data<[u64]:1,12>, carried<[u64]:1,12>, spare<[u64]:1,3>).
#GroupAdd(data, bias, carried, spare, start, mode) -> :Start
  :Start
    | mode == 0u64 -> :Add([data[i] | i <- 1u64..=12u64], bias, carried, spare, start)
    | * -> :Add(data, bias, carried, spare, start)
  :Add(data, bias, carried, spare, i)
    | i > 11u64 -> :Done(data, carried, spare)
    | * -> {
        ~next := data
        next[i] = data[i] + bias[(i - 1u64) / 3u64 + 1u64]
      } -> :Add(next, bias, carried, spare, i + 1u64)
  :Done(data, carried, spare) => (data, carried, spare).
#GroupAdd(data<[u64]:1,12>, bias<[u64]:1,4>, carried<[u64]:1,12>, spare<[u64]:1,3>, start<u64>, mode<u64>)
"""

HARNESS = r"""
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::{Heap, mech_compact_allocate};
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
static ALLOCATION: AtomicUsize = AtomicUsize::new(0);
static DENY_AT: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct Status { status: u64, origin: u64 }
unsafe extern "C" {
    fn SYMBOL(heap: *mut c_void, input: *const u64, output: *mut u64) -> Status;
}

fn borrowed(data: &[u64], initialized: u64) -> [u64; 6] {
    [data.as_ptr() as u64, initialized, data.len() as u64, 1, initialized, 0]
}

fn owned(heap: &mut Heap, data: &[u64], len: u64) -> [u64; 6] {
    let mut view = [0; 6];
    assert_eq!(unsafe { mech_compact_allocate(heap, data.len() as u64, 8, 8, 0, view.as_mut_ptr()) }, 0);
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), view[0] as *mut u64, data.len()) };
    [view[0], len, data.len() as u64, 1, len, view[5]]
}

fn check(start: u64, bad: usize, length: u64, groups: u64, owner: u64, mode: u64, deny: usize) {
    let mut data = [19, 22, 13, 15, 61, 19, 70, 58, 42, 74, 15, 78];
    if bad != 0 { data[bad - 1] = u64::MAX; }
    let bias = [5, 0, 17, 31];
    let carried = [1, 2, 3, 3, 2, 1, 5, 6, 8, 8, 6, 5];
    let spare = [67, 97, 985];
    let mut heap = Heap::new();
    let input = if owner == 0 { borrowed(&data, length) } else { owned(&mut heap, &data, length) };
    let offsets = if owner == 3 {
        [input[0], groups, 12, 1, groups, input[5]]
    } else {
        borrowed(&bias, groups)
    };
    let unchanged = if owner == 2 { input } else { borrowed(&carried, 12) };
    let mut packet = [0; INPUT_WORDS];
    packet[DATA..DATA+6].copy_from_slice(&input);
    packet[BIAS..BIAS+6].copy_from_slice(&offsets);
    packet[CARRIED..CARRIED+6].copy_from_slice(&unchanged);
    packet[SPARE..SPARE+6].copy_from_slice(&borrowed(&spare, 3));
    packet[START] = start;
    packet[MODE] = mode;
    ALLOCATION.store(0, SeqCst);
    DENY_AT.store(deny, SeqCst);
    let mut output = [u64::MAX; 18];
    let status = unsafe { SYMBOL((&mut heap as *mut Heap).cast(), packet.as_ptr(), output.as_mut_ptr()) };
    DENY_AT.store(0, SeqCst);
    let attempts = ALLOCATION.load(SeqCst);
    let mut expected = data;
    let valid = (|| {
        if mode == 0 && length != 12 { return None; }
        for i in start..=11 {
            if i == 0 || i > length { return None; }
            let group = (if DIFFERENT_INDEX { i } else { i - 1 }) / 3;
            if group >= groups { return None; }
            let offset = if owner == 3 { data[group as usize] } else { bias[group as usize] };
            expected[i as usize - 1] = expected[i as usize - 1].checked_add(offset)?;
        }
        Some(())
    })().is_some();
    let visible = if status.status == 0 {
        assert!(valid, "{start} {bad} {length} {groups} {owner} {mode} {deny}");
        let mut values = Vec::new();
        let output_length = if mode == 0 { 12 } else { length as usize };
        let carried = if owner == 2 { &data[..length as usize] } else { &carried };
        for (view, wanted) in output.chunks_exact(6).zip([&expected[..output_length], carried, &spare]) {
            assert_eq!(view[1], wanted.len() as u64);
            assert!(view[2] >= view[1] && view[3] * view[4] == view[1]);
            let actual = unsafe { std::slice::from_raw_parts(view[0] as *const u64, wanted.len()) };
            assert_eq!(actual, wanted, "{start} {bad} {length} {groups} {owner} {mode} {deny}");
            values.extend_from_slice(actual);
        }
        values
    } else {
        assert!(!valid || (deny > 0 && attempts >= deny), "{start} {bad} {length} {groups} {owner} {mode} {deny} {} {}", status.status, status.origin);
        assert_eq!(output, [u64::MAX; 18]);
        Vec::new()
    };
    println!("{start} {bad} {length} {groups} {owner} {mode} {deny} {} {} {attempts} {} {} {} {} {visible:?}",
        status.status, status.origin, heap.counters.payload_requests, heap.counters.initialized_bytes_copied,
        heap.counters.zeroed_bytes, heap.counters.live_payload_bytes);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
}

fn main() {
    for (start, bad, length, groups) in [
        (1, 0, 12, 4), (2, 0, 12, 4), (3, 0, 12, 4), (11, 0, 12, 4),
        (12, 0, 12, 4), (0, 0, 12, 4), (u64::MAX, 0, 12, 4),
        (1, 1, 12, 4), (1, 2, 12, 4), (1, 3, 12, 4),
        (1, 6, 12, 4), (2, 7, 12, 4), (2, 8, 12, 4),
        (1, 4, 12, 4), (1, 5, 12, 4), (1, 7, 12, 4), (1, 8, 12, 4),
        (1, 9, 12, 4), (1, 10, 12, 4), (1, 11, 12, 4),(1, 12, 12, 4),
        (1, 0, 12, 2), (1, 0, 7, 4), (5, 0, 12, 0),
    ] {
        for (owner, mode) in [(0, 0), (0, 1), (1, 1), (2, 0), (2, 1), (3, 0), (3, 1)] {
            for deny in [0, 1, 2] { check(start, bad, length, groups, owner, mode, deny); }
        }
    }
}
"""


def probe(driver, form, different_index, folder, expected_run, width):
    folder.mkdir(parents=True)
    source = SOURCE.replace("(i - 1u64) / 3u64", "i / 3u64") if different_index else SOURCE
    last = 12 if width == 12 else 11
    source = source.replace("/ 3u64", f"/ {width}u64").replace("i > 11u64", f"i > {last}u64")
    (folder / "main.mec").write_text(source)
    inputs = dict(start=dict(u64=1), mode=dict(u64=0))
    for label, length in (("data", 12), ("bias", 4), ("carried", 12), ("spare", 3)):
        inputs[label] = dict(shape=[1, length], element="u64", values=list(range(length)))
    write(folder / "inputs.json", inputs)
    mode = "emit-compact" if form == "original" else "emit-compact-decoded"
    result = json.loads(run([str(driver), "main.mec", "inputs.json", "0", mode + "=entry.o"],
                            folder, "compile"))
    assert result["status"] == "ok", result
    metadata = read(folder / "entry.metadata.json")
    runs = metadata.get("grouped_add_runs", [])
    if expected_run:
        assert len(runs) == 1 and runs[0]["group_width"] == width and runs[0]["last"] == last, runs
    else:
        assert not runs, runs
    assert metadata["output_words"] == 18
    code = HARNESS.replace("SYMBOL", metadata["symbol"]).replace("INPUT_WORDS", str(metadata["input_words"]))
    code = code.replace("DIFFERENT_INDEX", str(different_index).lower()).replace(" / 3;",f" / {width};").replace("start..=11",f"start..={last}")
    for port in metadata["inputs"]:
        label = bytes.fromhex(port["name"].removeprefix("mech-source-input-")).decode().upper()
        code = code.replace(label, str(port["input_offset"]))
    (folder / "probe.rs").write_text(code)
    shutil.copytree(REPOSITORY / "hosts/gpu/src/native_artifact/compact_runtime", folder / "compact_runtime")
    runtime = folder / "compact_runtime/mod.rs"
    code = runtime.read_text()
    site = code.index("        if stride == 0 || alignment == 0", code.index("fn allocate_numeric_scratch<"))
    runtime.write_text(code[:site] + INJECT + code[site:])
    run(["rustc", "--edition=2024", "-O", "-C", "link-arg=entry.o", "probe.rs", "-o", "probe"], folder, "link")
    outcomes = run(["./probe"], folder, "execute").splitlines()
    write(folder / "outcomes.json", outcomes)
    return outcomes


def verify(before, candidate, out):
    def check(case):
        different_index, form, width = case
        name = ("alternate-index" if different_index else "grouped-add") + f"-{width}/" + form
        a = probe(before, form, different_index, out / name / "before", not different_index, width)
        b = probe(candidate, form, different_index, out / name / "after", not different_index, width)
        if a != b:
            mismatch = next(((i, old, new) for i, (old, new) in enumerate(zip(a, b)) if old != new), None)
            raise AssertionError((name, len(a), len(b), mismatch))
        print(name, len(a), "identical outcomes", flush=True)
        return name, len(a)

    cases = [(different, form, w) for w in (3,4,8,12) for different in (False, True) for form in ("original", "decoded")]
    with ThreadPoolExecutor(max_workers=2) as pool:
        write(out / "results.json", dict(pool.map(check, cases)))


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for name in ("before", "candidate", "out"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    verify(args.before.resolve(), args.candidate.resolve(), args.out.resolve())
