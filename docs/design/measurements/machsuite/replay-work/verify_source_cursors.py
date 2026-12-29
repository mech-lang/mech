"""Compare the private two-cursor selection with the original checked paths."""

from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shutil

from recover_workers import REPOSITORY, read, run, write
from verify_range_replay import INJECT

SOURCE = """#SelectRange(items<[ITEM]:1,12>, seed<[ITEM]:1,12>, first<u64>, groups<u64>, cursor<u64>, low<u64>, high<u64>, mode<u64>) => <([ITEM]:1,12, u64, u64, u64)>
  | :Start
  | :Choose(items<[ITEM]:1,12>, dest<[ITEM]:1,12>, first<u64>, groups<u64>, at<u64>, lo<u64>, hi<u64>)
  | :Done(dest<[ITEM]:1,12>, at<u64>, lo<u64>, hi<u64>).
#SelectRange(items, seed, first, groups, cursor, low, high, mode) -> :Start
  :Start
    | mode == 0u64 -> :Choose(items, [seed[k] | k <- 1u64..=12u64], first, groups, cursor, low, high)
    | * -> :Choose(items, seed, first, groups, cursor, low, high)
  :Choose(items, dest, first, groups, at, lo, hi)
    | at >= LIMIT -> :Done(dest, at, lo, hi)
    | * -> {
        take-high := TEST
        item := (take-high? | true => items[hi] | false => items[lo])
        next-lo := (take-high? | true => lo | false => lo + 1u64)
        next-hi := (take-high? | true => hi - 1u64 | false => hi)
        ~next := dest
        next[at] = item
      } -> :Choose(items, next, first, groups, at + 1u64, next-lo, next-hi)
  :Done(dest, at, lo, hi) => (dest, at, lo, hi).
#SelectRange(items<[ITEM]:1,12>, seed<[ITEM]:1,12>, first<u64>, groups<u64>, cursor<u64>, low<u64>, high<u64>, mode<u64>)
"""

HARNESS = r"""
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::{Heap, mech_compact_allocate};
use std::{ffi::c_void, sync::atomic::{AtomicUsize, Ordering::SeqCst}};
static ALLOCATION: AtomicUsize = AtomicUsize::new(0);
static DENY_AT: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct Status { status: u64, origin: u64 }
unsafe extern "C" {
    fn SYMBOL(heap: *mut c_void, input: *const u64, output: *mut u64) -> Status;
}

fn borrowed(data: &[u64], len: u64) -> [u64; 6] {
    [data.as_ptr() as u64, len, data.len() as u64, 1, len, 0]
}

fn owned(heap: &mut Heap, data: &[u64], len: u64) -> [u64; 6] {
    let mut view = [0; 6];
    assert_eq!(unsafe { mech_compact_allocate(heap, data.len() as u64, 8, 8, 0, view.as_mut_ptr()) }, 0);
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), view[0] as *mut u64, data.len()) };
    [view[0], len, data.len() as u64, 1, len, view[5]]
}

fn check([cursor, lo, hi, first, groups, in_len, out_len, input]: [u64; 8], ownership: u64, mode: u64, deny: usize) {
    let mut items = [0i64, -17, 7, i64::MIN, 1, 1, 5, i64::MAX, 7, 7, -2, 0].map(|x| x as u64);
    match input {
        1 => items.fill(3),
        2 => items.reverse(),
        3 => items.fill(u64::MAX),
        _ => (),
    }
    let seed = [41; 12];
    let mut heap = Heap::new();
    let (source, dest, initial) = match ownership {
        0 => (borrowed(&items, in_len), borrowed(&seed, out_len), seed),
        1 => (borrowed(&items, in_len), owned(&mut heap, &seed, out_len), seed),
        2 => (borrowed(&items, in_len), borrowed(&items, out_len), items),
        3 | 4 => {
            let dest = owned(&mut heap, &items, out_len);
            let source = [dest[0], in_len, 12, 1, in_len, if ownership == 3 { dest[5] } else { 0 }];
            (source, dest, items)
        }
        _ => unreachable!(),
    };
    let mut packet = [0; INPUT_WORDS];
    packet[ITEMS..ITEMS + 6].copy_from_slice(&source);
    packet[SEED..SEED + 6].copy_from_slice(&dest);
    packet[CURSOR] = cursor;
    packet[LOW] = lo;
    packet[HIGH] = hi;
    packet[FIRST] = first;
    packet[GROUPS] = groups;
    packet[MODE] = mode;
    ALLOCATION.store(0, SeqCst);
    DENY_AT.store(deny, SeqCst);
    let mut output = [u64::MAX; 9];
    let status = unsafe { SYMBOL((&mut heap as *mut Heap).cast(), packet.as_ptr(), output.as_mut_ptr()) };
    DENY_AT.store(0, SeqCst);
    let attempts = ALLOCATION.load(SeqCst);

    let expected = (|| {
        if mode == 0 && out_len != 12 { return None; }
        let mut dest = initial;
        let (mut at, mut lo, mut hi) = (cursor, lo, hi);
        loop {
            let end = LIMIT_EXPRESSION;
            if at >= end { break; }
            if lo == 0 || hi == 0 || lo > in_len || hi > in_len || at == 0 || at > out_len {
                return None;
            }
            let left = items[(lo - 1) as usize];
            let right = items[(hi - 1) as usize];
            let take_high = if UNSIGNED { left <= right } else { (right as i64) < (left as i64) };
            let value = if take_high { right } else { left };
            if take_high { hi -= 1; } else { lo += 1; }
            dest[(at - 1) as usize] = value;
            at += 1;
        }
        Some((dest, [at, lo, hi]))
    })();
    let values = if status.status == 0 {
        assert_eq!(output[1], out_len);
        assert!(output[2] >= output[1] && output[3] * output[4] == output[1]);
        let data = unsafe { std::slice::from_raw_parts(output[0] as *const u64, out_len as usize) };
        if ownership != 4 || mode == 0 {
            let (wanted, indices) = expected.expect("oracle succeeded");
            assert_eq!(data, &wanted[..out_len as usize]);
            assert_eq!(&output[6..], &indices);
        }
        [data, &output[6..]].concat()
    } else {
        if ownership != 4 || mode == 0 {
            assert!(expected.is_none() || (deny != 0 && attempts >= deny));
        }
        assert_eq!(output, [u64::MAX; 9]);
        Vec::new()
    };
    println!("{cursor} {lo} {hi} {first} {groups} {in_len} {out_len} {input} {ownership} {mode} {deny} {} {} {attempts} {} {} {} {} {values:?}",
        status.status, status.origin, heap.counters.payload_requests, heap.counters.initialized_bytes_copied,
        heap.counters.zeroed_bytes, heap.counters.live_payload_bytes);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
}

fn main() {
    for case in [
        [1,1,12,1,4,12,12,0], [1,1,12,1,4,12,12,1], [1,1,12,1,4,12,12,2],
        [1,1,12,1,4,12,12,3], [3,2,8,2,2,12,12,0], [3,3,6,1,2,12,12,1],
        [5,6,4,1,2,12,12,0], [4,6,6,2,1,12,12,0], [4,1,1,2,1,12,12,0],
        [0,1,12,1,2,12,12,0], [1,0,12,1,2,12,12,0], [1,1,0,1,2,12,12,0],
        [5,3,6,1,1,12,12,0], [2,2,8,u64::MAX,1,12,12,0],
        [2,2,8,1,u64::MAX,12,12,0], [1,1,12,1,2,9,12,0], [1,1,12,1,2,12,4,0],
        [6,2,13,1,2,12,12,0], [1,5,5,1,2,12,12,1], [12,1,12,1,4,12,12,2],
    ] {
        for ownership in 0..=4 {
            for mode in 0..=1 {
                for deny in [0, 1, 2] { check(case, ownership, mode, deny); }
            }
        }
    }
}
"""


def probe(driver, form, variant, folder, selected):
    folder.mkdir(parents=True)
    unsigned = variant == "unsigned"
    element = "u64" if unsigned else "i64"
    source = SOURCE.replace("ITEM", element)
    limit, expression = {
        "moving-limit": ("hi", "hi"),
        "literal-limit": ("13u64", "13"),
        "carried-limit": ("first", "first"),
    }.get(variant, ("first + 3u64 * groups", "first.checked_add(groups.checked_mul(3)?)?"))
    source = source.replace("LIMIT", limit)
    source = source.replace("TEST", "items[lo] <= items[hi]" if unsigned else "items[hi] < items[lo]")
    (folder / "main.mec").write_text(source)
    values = dict(first=1, groups=4, cursor=1, low=1, high=12, mode=0)
    inputs = {name: {"u64": value} for name, value in values.items()}
    for name in ("items", "seed"):
        inputs[name] = dict(shape=[1, 12], element=element, values=[0]*12)
    write(folder / "inputs.json", inputs)
    command = "emit-compact" if form == "original" else "emit-compact-decoded"
    result = json.loads(run([driver, "main.mec", "inputs.json", "0", command + "=entry.o"], folder, "compile"))
    assert result["status"] == "ok", result
    metadata = read(folder / "entry.metadata.json")
    runs = metadata.get("ordered_selection_runs", [])
    assert len(runs) == int(selected), (variant, form, runs)
    assert metadata["output_words"] == 9
    code = HARNESS.replace("SYMBOL", metadata["symbol"]).replace("INPUT_WORDS", str(metadata["input_words"]))
    code = code.replace("UNSIGNED", str(unsigned).lower()).replace("LIMIT_EXPRESSION", expression)
    for port in metadata["inputs"]:
        label = bytes.fromhex(port["name"].removeprefix("mech-source-input-")).decode()
        code = code.replace(label.upper(), str(port["input_offset"]))
    (folder / "probe.rs").write_text(code)
    shutil.copytree(REPOSITORY / "hosts/gpu/src/native_artifact/compact_runtime", folder / "compact_runtime")
    runtime = folder / "compact_runtime/mod.rs"
    text = runtime.read_text()
    at = text.index("        if stride == 0 || alignment == 0", text.index("fn allocate_numeric_scratch<"))
    runtime.write_text(text[:at] + INJECT + text[at:])
    run(["rustc", "--edition=2024", "-O", "-C", "link-arg=entry.o", "probe.rs", "-o", "probe"], folder, "link")
    outcomes = run(["./probe"], folder, "execute").splitlines()
    write(folder / "outcomes.json", outcomes)
    return outcomes


def verify(baseline, candidate, out):
    def compare(case):
        variant, form = case
        name = f"{variant}/{form}"
        before = probe(baseline, form, variant, out / name / "before", variant != "moving-limit")
        after = probe(candidate, form, variant, out / name / "after", variant != "moving-limit")
        if before != after:
            mismatch = next(((i, a, b) for i, (a, b) in enumerate(zip(before, after)) if a != b), None)
            raise AssertionError((name, len(before), len(after), mismatch))
        print(name, len(after), "matching outcomes", flush=True)
        return name, len(after)

    variants = ("signed", "unsigned", "moving-limit", "literal-limit", "carried-limit")
    tasks = [(variant, form) for variant in variants for form in ("original", "decoded")]
    with ThreadPoolExecutor(max_workers=2) as workers:
        write(out / "results.json", dict(workers.map(compare, tasks)))


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for name in ("baseline", "candidate", "out"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    verify(args.baseline.resolve(), args.candidate.resolve(), args.out.resolve())
