"""Exercise a reflected copy across arbitrary bounds and ownership modes."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shutil

from recover_workers import REPOSITORY, read, run, write
from verify_range_replay import INJECT


SOURCE = """#CopyInterval(values<[i64]:1,12>, seed<[i64]:1,12>, first<u64>, width<u64>, start<u64>, mode<u64>) => <[i64]:1,12>
  | :Start
  | :Copy(values<[i64]:1,12>, scratch<[i64]:1,12>, width<u64>, first<u64>, at<u64>)
  | :Done(result<[i64]:1,12>).
#CopyInterval(values, seed, first, width, start, mode) -> :Start
  :Start
    | mode == 0u64 -> :Copy(values, [0i64 | i <- 1u64..=12u64], width, first, start)
    | mode == 1u64 -> :Copy(values, seed, width, first, start)
    | * -> :Copy(values, values, width, first, start)
  :Copy(values, scratch, width, first, at)
    | at < first + width * 2u64 -> {
        midpoint := first + width
        last := first + width * 2u64 - 1u64
        index := (at < midpoint? | true => at | false => last - (at - midpoint))
        ~next := scratch
        next[at] = values[index]
      } -> :Copy(values, next, width, first, at + 1u64)
    | * -> :Done(scratch)
  :Done(result) => result.
#CopyInterval(values<[i64]:1,12>, seed<[i64]:1,12>, first<u64>, width<u64>, start<u64>, mode<u64>)
"""

HARNESS = r"""
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::{Heap, mech_compact_allocate};
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
static DENY_AT: AtomicUsize = AtomicUsize::new(0);
static ALLOCATION: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct Status { status: u64, origin: u64 }
unsafe extern "C" {
    fn SYMBOL(heap: *mut c_void, input: *const u64, output: *mut u64) -> Status;
}

fn check(first: u64, width: u64, start: u64, mode: u64, length: u64, ownership: u64, deny: usize, negative: bool) {
    let values = [i64::MIN, 2, -3, 4, -5, 6, 7, 8, 9, 10, i64::MAX, -12].map(|v| v as u64);
    let seed = [i64::MIN, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120].map(|v| v as u64);
    let mut packet = [0u64; INPUT_WORDS];
    let mut heap = Heap::new();
    let mut src = [values.as_ptr() as u64, length, 12, 1, length, 0];
    let mut dst = [seed.as_ptr() as u64, 12, 12, 1, 12, 0];
    if ownership != 0 {
        let mut view = [0; 6];
        assert_eq!(unsafe { mech_compact_allocate(&mut heap, 12, 8, 8, 0, view.as_mut_ptr()) }, 0);
        let stored = if ownership == 1 { &seed } else { &values };
        unsafe { std::ptr::copy_nonoverlapping(stored.as_ptr(), view[0] as *mut u64, 12) };
        dst = [view[0], 12, 12, 1, 12, view[5]];
        if ownership == 2 {
            src = dst;
            src[1] = length;
            src[4] = length;
        }
    }
    packet[SRC..SRC + 6].copy_from_slice(&src);
    packet[DST..DST + 6].copy_from_slice(&dst);
    packet[FIRST] = first;
    packet[WIDTH] = width;
    packet[START] = start;
    packet[MODE] = mode;
    let mut output = [u64::MAX; 6];
    ALLOCATION.store(0, SeqCst);
    DENY_AT.store(deny, SeqCst);
    let status = unsafe { SYMBOL((&mut heap as *mut Heap).cast(), packet.as_ptr(), output.as_mut_ptr()) };
    DENY_AT.store(0, SeqCst);
    let count = ALLOCATION.load(SeqCst);
    let output_length = if mode == 2 { length } else { 12 };
    let mut expected = match mode {
        0 => [0; 12],
        1 if ownership != 2 => seed,
        _ => values,
    };
    let end = width.checked_mul(2).and_then(|width| first.checked_add(width));
    let valid = end.is_some_and(|end| {
        for at in start..end {
            let middle = first + width;
            let relative = if negative { first } else { middle };
            let index = if at < middle { Some(at) } else { (end - 1).checked_sub(at - relative) };
            let Some(index) = index.filter(|&index| index > 0 && index <= length) else { return false; };
            if at == 0 || at > output_length { return false; }
            expected[at as usize - 1] = values[index as usize - 1];
        }
        true
    });
    let visible = if status.status == 0 {
        assert!(valid, "{first} {width} {start}");
        let [data, length, capacity, rows, columns, _] = output;
        assert_eq!([length, rows, columns], [output_length, 1, output_length]);
        assert!(capacity >= length);
        let words = unsafe { std::slice::from_raw_parts(data as *const u64, length as usize) };
        assert_eq!(words, &expected[..length as usize], "{first} {width} {start} {mode} {ownership}");
        words.to_vec()
    } else {
        assert!(!valid || (deny > 0 && count >= deny), "{first} {width} {start}");
        assert_eq!(output, [u64::MAX; 6]);
        Vec::new()
    };
    let requests = heap.counters.payload_requests;
    let copies = heap.counters.initialized_bytes_copied;
    let filled = heap.counters.zeroed_bytes;
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
    println!("{first} {width} {start} {mode} {length} {ownership} {deny} {} {} {count} {requests} {copies} {filled} {visible:?}",
             status.status, status.origin);
}

fn main() {
    for (first, width, at, length) in [
        (1, 1, 1, 12), (1, 5, 1, 12), (2, 4, 2, 12),
        (2, 4, 4, 12), (2, 4, 7, 12), (2, 4, 10, 12),
        (4, 3, 2, 12), (0, 3, 0, 12), (1, 0, 1, 12),
        (2, 4, 2, 7), (9, 4, 9, 12), (2, u64::MAX, 2, 12),
        (u64::MAX, 3, u64::MAX, 12), (u64::MAX - 6, 3, u64::MAX - 6, 12),
    ] {
        for (mode, owner) in [(0, 0), (1, 0), (1, 1), (1, 2), (2, 0), (2, 2)] {
            for deny in [0, 1, 2] {
                check(first, width, at, mode, length, owner, deny, IS_NEGATIVE);
            }
        }
    }
}
"""


def probe(driver, form, fixture, where, expected_run):
    where.mkdir(parents=True)
    negative = fixture == "different-index"
    source = SOURCE.replace("last - (at - midpoint)", "last - (at - first)") if negative else SOURCE
    (where / "main.mec").write_text(source)
    inputs = dict(values=dict(shape=[1, 12], element="i64", values=list(range(12))),
                  seed=dict(shape=[1, 12], element="i64", values=[0] * 12),
                  first=dict(u64=1), width=dict(u64=5), start=dict(u64=1), mode=dict(u64=0))
    write(where / "inputs.json", inputs)
    mode = "emit-compact" if form == "original" else "emit-compact-decoded"
    compiled = json.loads(run([str(driver), "main.mec", "inputs.json", "0", mode + "=entry.o"],
                              where, "compile"))
    assert compiled["status"] == "ok", compiled
    metadata = read(where / "entry.metadata.json")
    assert bool(metadata.get("mirrored_copy_runs")) == expected_run, metadata.get("mirrored_copy_runs")
    offsets = {bytes.fromhex(port["name"].removeprefix("mech-source-input-")).decode(): str(port["input_offset"])
               for port in metadata["inputs"]}
    code = HARNESS.replace("SYMBOL", metadata["symbol"]).replace("INPUT_WORDS", str(metadata["input_words"]))
    for key, port in (("SRC", "values"), ("DST", "seed"), ("FIRST", "first"),
                      ("WIDTH", "width"), ("START", "start"), ("MODE", "mode")):
        code = code.replace(key, offsets[port])
    (where / "probe.rs").write_text(code.replace("IS_NEGATIVE", str(negative).lower()))
    shutil.copytree(REPOSITORY / "hosts/gpu/src/native_artifact/compact_runtime", where / "compact_runtime")
    runtime = where / "compact_runtime/mod.rs"
    source = runtime.read_text()
    site = source.index("        if stride == 0 || alignment == 0", source.index("fn allocate_numeric_scratch<"))
    runtime.write_text(source[:site] + INJECT + source[site:])
    run(["rustc", "--edition=2024", "-O", "-C", "link-arg=entry.o", "probe.rs", "-o", "probe"],
        where, "link")
    outcomes = run(["./probe"], where, "execute").splitlines()
    write(where / "outcomes.json", outcomes)
    return outcomes


def verify(before, candidate, out):
    def check(case):
        fixture, form = case
        a = probe(before, form, fixture, out / fixture / form / "before", False)
        b = probe(candidate, form, fixture, out / fixture / form / "after", fixture == "copy")
        assert a == b, case
        print(fixture, form, len(b), "matching outcomes", flush=True)
        return "/".join(case), len(b)

    cases = [(fixture, form) for fixture in ("copy", "different-index") for form in ("original", "decoded")]
    with ThreadPoolExecutor(max_workers=2) as pool:
        write(out / "results.json", dict(pool.map(check, cases)))


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for name in ("before", "candidate", "out"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    verify(args.before.resolve(), args.candidate.resolve(), args.out.resolve())
