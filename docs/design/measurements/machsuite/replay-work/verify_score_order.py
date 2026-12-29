"""Verify ordered row evaluation, ties, ownership and checked resumption."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
from itertools import permutations
import shutil

from recover_workers import REPOSITORY, read, run, write
from verify_range_replay import INJECT

SOURCE = """best(a<i64>, b<i64>) => <i64> := (a > b? | true => a | false => b).
cell(r<u64>, c<u64>) => (index<u64>) :=
  index := (r - 1u64) * 6u64 + c.

#ScoreRows(seq-a<[u8]:4,1>, seq-b<[u8]:4,1>, seed<[i64]:1,30>, trace-table<[u8]:1,30>, start-row<u64>, start-column<u64>, mode<u64>) => <([i64]:1,30, [u8]:1,30)>
  | :Start
  | :Cell(scores<[i64]:1,30>, directions<[u8]:1,30>, row<u64>, column<u64>)
  | :Done(scores<[i64]:1,30>, directions<[u8]:1,30>).
#ScoreRows(seq-a, seq-b, seed, trace-table, start-row, start-column, mode) -> :Start
  :Start
    | mode == 0u64 -> :Cell([seed[i] | i <- 1u64..=30u64], [trace-table[i] | i <- 1u64..=30u64], start-row, start-column)
    | mode == 1u64 -> :Cell([seed[i] | i <- 1u64..=30u64], trace-table, start-row, start-column)
    | mode == 2u64 -> :Cell(seed, [trace-table[i] | i <- 1u64..=30u64], start-row, start-column)
    | * -> :Cell(seed, trace-table, start-row, start-column)
  :Cell(scores, directions, row, column)
    | row > 5u64 -> :Done(scores, directions)
    | column > 5u64 -> :Cell(scores, directions, row + 1u64, 2u64)
    | * -> {
        equal := seq-a[column - 1u64] == seq-b[row - 1u64]
        gain := (equal? | true => 4i64 | false => 0i64 - 3i64)
        diagonal := scores[cell(row - 1u64, column - 1u64)] + gain
        up := scores[cell(row - 1u64, column)] - 5i64
        left := scores[cell(row, column - 1u64)] + 2i64
        score := best(diagonal, best(up, left))
        direction := (score == up? | true => 7u8 | false => (score == diagonal? | true => 11u8 | false => 5u8))
        ~next-scores := scores
        ~next-directions := directions
        next-scores[cell(row, column)] = score
        next-directions[cell(row, column)] = direction
      } -> :Cell(next-scores, next-directions, row, column + 1u64)
  :Done(scores, directions) => (scores, directions).
#ScoreRows(seq-a<[u8]:4,1>, seq-b<[u8]:4,1>, seed<[i64]:1,30>, trace-table<[u8]:1,30>, start-row<u64>, start-column<u64>, mode<u64>)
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

fn borrowed(data: u64, length: usize, capacity: usize) -> [u64; 6] {
    [data, length as u64, capacity as u64, 1, length as u64, 0]
}

fn owned<T: Copy>(heap: &mut Heap, data: &[T], len: usize) -> [u64; 6] {
    let mut view = [0; 6];
    assert_eq!(unsafe {
        mech_compact_allocate(heap, data.len() as u64, std::mem::size_of::<T>() as u64,
            std::mem::align_of::<T>() as u64, 0, view.as_mut_ptr())
    }, 0);
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), view[0] as *mut T, data.len()) };
    [view[0], len as u64, data.len() as u64, 1, len as u64, view[5]]
}

fn index(r: usize, c: usize) -> usize {
    (r-1)*6 + c-1
}

fn check(start_row: u64, start_column: u64, scenario: usize, owner: usize, mode: u64, deny: usize) {
    let mut seq_a = [23u8, 2, 3, 8];
    let mut seq_b = [23u8, 7, 3, 2];
    let mut seed = [0i64; 30];
    for i in 0..30 { seed[i] = (i as i64 % 14) - 7; }
    let mut directions = [99u8;30];
    let (mut al, mut bl, mut sl, mut dl) = (4usize, 4usize, 30usize, 30usize);
    match scenario {
        1 => seed[0] = i64::MAX,
        2 => { seed[0] = i64::MIN; seq_b[0] = 10; }
        3 => seed[1] = i64::MIN,
        4 => seed[6] = i64::MAX,
        5 => seed[3] = i64::MIN,
        6 => seed[19] = i64::MIN,
        7 => al = 2,
        8 => bl = 2,
        9 => sl = 21,
        10 => dl = 23,
        11 => { seq_b[0] = 1; seed = [3;30]; }
        12 => { seq_a = [1;4]; seq_b = [1;4]; seed = [0;30]; }
        13..=36 => {
            let place = [0,1,3,4,6,7][(scenario-13)/4];
            let cut = 1i64 << 62;
            seed[place] = [-cut-1,-cut,cut-1,cut][(scenario-13)%4];
        }
        37..=63 => {
            let n = (scenario - 37) as i64;
            seed[0] = n/9 - 4;
            seed[1] = n/3%3 + 5;
            seed[6] = n%3 - 2;
        }
        _ => (),
    }
    if owner == 2 || owner == 3 { directions[..4].copy_from_slice(&seq_a); }
    if owner == 4 { seq_b = seq_a; }
    let mut heap = Heap::new();
    let mut a = borrowed(seq_a.as_ptr() as u64, al, seq_a.len());
    let mut b = borrowed(seq_b.as_ptr() as u64, bl, seq_b.len());
    let mut s = borrowed(seed.as_ptr() as u64, sl, seed.len());
    let mut d = borrowed(directions.as_ptr() as u64, dl, directions.len());
    if owner == 1 || owner == 2 {
        s = owned(&mut heap, &seed, sl);
        d = owned(&mut heap, &directions, dl);
    }
    if owner == 2 || owner == 3 {
        a = [d[0], al as u64, d[2], al as u64, 1, d[5]];
    }
    if owner == 4 {
        b = [a[0], bl as u64, a[2], bl as u64, 1, a[5]];
    }
    let mut packet = [0u64; INPUT_WORDS];
    packet[SEQA..SEQA+6].copy_from_slice(&a);
    packet[SEQB..SEQB+6].copy_from_slice(&b);
    packet[SCORES..SCORES+6].copy_from_slice(&s);
    packet[DIRECTIONS..DIRECTIONS+6].copy_from_slice(&d);
    packet[ROW_START] = start_row;
    packet[COLUMN_START] = start_column;
    packet[MODE] = mode;
    ALLOCATION.store(0, SeqCst);
    DENY_AT.store(deny, SeqCst);
    let mut out = [u64::MAX; 12];
    let status = unsafe { SYMBOL((&mut heap as *mut Heap).cast(), packet.as_ptr(), out.as_mut_ptr()) };
    DENY_AT.store(0, SeqCst);
    let attempts = ALLOCATION.load(SeqCst);
    let valid = (|| {
        if (mode <= 1 && sl != 30) || ((mode == 0 || mode == 2) && dl != 30) {
            return None;
        }
        let mut row = start_row as usize;
        let mut column = start_column as usize;
        while row <= 5 {
            if column > 5 { row += 1; column = 2; continue; }
            if row < 2 || column < 2 || row-1 > bl || column-1 > al { return None; }
            let eq = seq_a[column-2] == seq_b[row-2];
            let target = index(row, column);
            if target >= sl || target >= dl { return None; }
            let diag = seed[index(row-1, column-1)].checked_add(if eq { 4 } else { -3 })?;
            let up = seed[index(row-1, column)].checked_sub(5)?;
            let left = seed[index(row, column-1)].checked_add(2)?;
            let score = diag.max(up.max(left));
            seed[target] = score;
            directions[target] = if score == up { if OTHER_CODE && !eq { 9 } else { 7 } }
                else if score == diag { 11 } else { 5 };
            column += 1;
        }
        Some(())
    })().is_some();
    let visible = if status.status == 0 {
        assert!(valid, "{start_row} {start_column} {scenario} {owner} {mode} {deny}");
        assert_eq!(out[1], sl as u64);
        assert_eq!(out[7], dl as u64);
        let scores = unsafe { std::slice::from_raw_parts(out[0] as *const i64, sl) };
        let trace = unsafe { std::slice::from_raw_parts(out[6] as *const u8, dl) };
        assert_eq!(scores, &seed[..sl], "{start_row} {start_column} {scenario} {owner} {mode} {deny}");
        assert_eq!(trace, &directions[..dl], "{start_row} {start_column} {scenario} {owner} {mode} {deny}");
        format!("{scores:?} {trace:?}")
    } else {
        assert!(!valid || (deny > 0 && attempts >= deny),
            "{start_row} {start_column} {scenario} {owner} {mode} {deny} {} {}", status.status, status.origin);
        assert_eq!(out, [u64::MAX; 12]);
        String::new()
    };
    println!("{start_row} {start_column} {scenario} {owner} {mode} {deny} {} {} {attempts} {} {} {} {} {visible}",
        status.status, status.origin, heap.counters.payload_requests, heap.counters.initialized_bytes_copied,
        heap.counters.zeroed_bytes, heap.counters.live_payload_bytes);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
}

fn main() {
    for (row, column, scenario) in [
        (2,2,0), (2,3,0), (3,2,0), (4,4,0), (5,5,0), (3,6,0), (6,1,0), (2,0,0), (1,2,0),
        (2,2,1), (2,2,2), (2,2,3), (2,2,4), (2,2,5), (2,2,6),
        (2,2,13), (2,2,14), (2,2,15), (2,2,16), (2,2,17), (2,2,18), (2,2,19), (2,2,20), (2,2,21), (2,2,22), (2,2,23), (2,2,24), (2,2,25), (2,2,26), (2,2,27), (2,2,28), (2,2,29), (2,2,30), (2,2,31), (2,2,32), (2,2,33), (2,2,34), (2,2,35), (2,2,36),
        (2,3,29), (2,3,30), (2,3,31), (2,3,32),
        (2,2,37), (2,2,38), (2,2,39), (2,2,40), (2,2,41), (2,2,42), (2,2,43), (2,2,44), (2,2,45), (2,2,46), (2,2,47), (2,2,48), (2,2,49), (2,2,50), (2,2,51), (2,2,52), (2,2,53), (2,2,54), (2,2,55), (2,2,56), (2,2,57), (2,2,58), (2,2,59), (2,2,60), (2,2,61), (2,2,62), (2,2,63),
        (2,2,7), (2,2,8), (2,2,9), (2,2,10), (2,2,11), (2,2,12),
    ] {
        for owner in 0..=4 {
            for mode in 0..=3 {
                for deny in [0, 1, 2] { check(row, column, scenario, owner, mode, deny); }
            }
        }
    }
}
"""


def probe(driver, form, alternate_code, folder, expected_run, gain, order):
    folder.mkdir(parents=True)
    source = SOURCE.replace("true => 7u8", "true => (equal? | true => 7u8 | false => 9u8)") if alternate_code else SOURCE
    source=source.replace("true => 4i64",f"true => {gain}i64")
    first,second,third=order
    names=dict(d="diagonal",u="up",l="left")
    values=dict(d=11,u=7,l=5)
    if not alternate_code:
        start=source.index("        direction :=")
        stop=source.index("        ~next-scores",start)
        source=source[:start]+f"        direction := (score == {names[first]}? | true => {values[first]}u8 | false => (score == {names[second]}? | true => {values[second]}u8 | false => {values[third]}u8))\n"+source[stop:]
    (folder / "main.mec").write_text(source)
    inputs = {"start-row": dict(u64=2), "start-column": dict(u64=2), "mode": dict(u64=0)}
    for label, shape, element in (
        ("seq-a", [4,1], "u8"), ("seq-b", [4,1], "u8"),
        ("seed", [1,30], "i64"), ("trace-table", [1,30], "u8"),
    ):
        inputs[label] = dict(shape=shape, element=element, values=[0]*(shape[0]*shape[1]))
    write(folder / "inputs.json", inputs)
    command = "emit-compact" if form == "original" else "emit-compact-decoded"
    result = json.loads(run([str(driver), "main.mec", "inputs.json", "0", command + "=entry.o"],
                            folder, "compile"))
    assert result["status"] == "ok", result
    metadata = read(folder / "entry.metadata.json")
    runs = metadata.get("score_row_runs", [])
    if expected_run:
        assert len(runs) == 1 and (runs[0]["rows"], runs[0]["columns"], runs[0]["stride"]) == (5, 5, 6), runs
    else:
        assert not runs, runs
    assert metadata["output_words"] == 12
    code = HARNESS.replace("if eq { 4 }",f"if eq {{ {gain} }}").replace("SYMBOL", metadata["symbol"]).replace("INPUT_WORDS", str(metadata["input_words"]))
    if not alternate_code:
        names["d"]="diag"
        start=code.index("            directions[target] =")
        stop=code.index("            column +=",start)
        code=code[:start]+f"            directions[target] = if score == {names[first]} {{ {values[first]} }} else if score == {names[second]} {{ {values[second]} }} else {{ {values[third]} }};\n"+code[stop:]
    code = code.replace("OTHER_CODE", str(alternate_code).lower())
    labels = {"seq-a": "SEQA", "seq-b": "SEQB", "seed": "SCORES", "trace-table": "DIRECTIONS",
              "start-row": "ROW_START", "start-column": "COLUMN_START", "mode": "MODE"}
    for port in metadata["inputs"]:
        label = bytes.fromhex(port["name"].removeprefix("mech-source-input-")).decode()
        code = code.replace(labels[label], str(port["input_offset"]))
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
        alternate, form, gain, order = case
        name = ("alternate-tie-code" if alternate else "score-row") + "-" + str(gain) + "-" + order + "/" + form
        a = probe(before, form, alternate, out / name / "before", not alternate, gain, order)
        b = probe(candidate, form, alternate, out / name / "after", not alternate, gain, order)
        if a != b:
            mismatch = next(((i, old, new) for i, (old, new) in enumerate(zip(a, b)) if old != new), None)
            raise AssertionError((name, len(a), len(b), mismatch))
        print(name, len(a), "identical outcomes", flush=True)
        return name, len(a)

    cases = [(False,form,4,"".join(order)) for order in permutations("dul") for form in ("original","decoded")]
    cases += [(alt,form,delta,"udl") for alt,delta in [(True,4),(False,2**60),(False,2**60+1)] for form in ("original","decoded")]
    with ThreadPoolExecutor(max_workers=2) as pool:
        write(out / "results.json", dict(pool.map(check, cases)))


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for name in ("before", "candidate", "out"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    verify(args.before.resolve(), args.candidate.resolve(), args.out.resolve())
