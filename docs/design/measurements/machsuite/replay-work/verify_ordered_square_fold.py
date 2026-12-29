"""Compare exact ordered-fold values and rejected-span failures across artifacts."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shutil

from recover_workers import REPOSITORY, read, run, write

SOURCE = """#Squares(values<[f64]:ROWS,COLUMNS>, start<u64>, seed<f64>) => <f64>
  | :Acc(i<u64>, s<f64>)
  | :Done(s<f64>).
#Squares(values, start, seed) -> :Acc(start, seed)
  :Acc(i, s)
    | i <= 6u64 -> {
        offset := i - 1u64
        value := ACCESS
      } -> :Acc(i + STEP, s + value * value)
    | * -> :Done(s)
  :Done(s) => s.

square-result := #Squares(values<[f64]:ROWS,COLUMNS>, start<u64>, seed<f64>)
"""

WORKER = r"""
use std::ffi::c_void;

#[repr(C)]
struct NativeStatus { status: u64, origin: u64 }

unsafe extern "C" {
    fn SYMBOL(HEAP_PARAMETER, input: *const u64, output: *mut u64) -> NativeStatus;
}

fn one(label: &str, contents: &[f64], shape: [u64; 2], len: u64, start: u64, seed: f64) {
    assert!(len <= contents.len() as u64);
    let mut input = [0; INPUT_WORDS];
    input[ARRAY..ARRAY + 6].copy_from_slice(&[
        contents.as_ptr() as u64, len, contents.len() as u64, shape[0], shape[1], 0
    ]);
    input[CURSOR] = start;
    input[SEED] = seed.to_bits();
    let mut output = [u64::MAX; 1];
    HEAP_SETUP
    let result = unsafe { SYMBOL(HEAP_ARGUMENT, input.as_ptr(), output.as_mut_ptr()) };
    if result.status != 0 {
        assert_eq!(output[0], u64::MAX);
    }
    println!("{label} {} {} {:016x}", result.status, result.origin, output[0]);
}

fn main() {
    let shape = [ROWS, COLUMNS];
    let burst = [2e-30, -1.0, -0.0, 3.0, -1.5, 1e-18];
    for start in [0, 1, 2, 3, 4, 5, 6, 7, u64::MAX] {
        one(&format!("cursor {start}"), &burst, shape, 6, start, -2.0);
    }
    for size in [0, 1, 3, 5] {
        one(&format!("short {size}"), &burst, shape, size, 1, 0.0);
    }
    one("incompatible geometry", &burst, [3, 2], 6, 1, 0.0);
    one("exhausted incompatible geometry", &burst, [3, 2], 6, 7, -0.0);
    one("signed zero", &[-0.0; 6], shape, 6, 1, -0.0);
    one("ordered operands", &[8.0, 1.0, 1.5, -0.0, 5e7, 1e-10], shape, 6, 1, -1e16);
    one("infinity and subnormal", &[f64::INFINITY, f64::from_bits(1), 0.0, 1.0, 1.0, 1.0], shape, 6, 1, 3.5);
    one("preserved NaN order",
        &[f64::from_bits(0x7ff8_0000_0001_2345), -0.0, 0.0, f64::from_bits(0xfff8_0000_0001_1122), 1.0, 1.0],
        shape, 6, 1, f64::from_bits(0x7ff8_0000_0002_0000));
    one("recovery", &burst, shape, 6, 1, 4.0);
}
"""


def compile_fixture(driver, folder, shape, access, step, form):
    folder.mkdir(parents=True)
    source = (SOURCE.replace("ROWS", str(shape[0])).replace("COLUMNS", str(shape[1]))
              .replace("ACCESS", access).replace("STEP", step))
    (folder / "main.mec").write_text(source)
    write(folder / "inputs.json", {"values": {"shape": shape, "element": "f64", "values": [1.0] * 6},
                                  "start": {"u64": 1}, "seed": 0.0})
    selector = "emit-compact" if form == "original" else "emit-compact-decoded"
    result = json.loads(run([str(driver), "main.mec", "inputs.json", "0", selector+"=entry.o"], folder, "compile"))
    assert result["status"] == "ok", result
    return read(folder / "entry.metadata.json")


def replay(folder, metadata, shape):
    offsets = {bytes.fromhex(field["name"].removeprefix("mech-source-input-")).decode(): field["input_offset"]
               for field in metadata["inputs"]}
    assert metadata["output_words"] == 1
    worker = WORKER.replace("SYMBOL", metadata["symbol"]).replace("INPUT_WORDS", str(metadata["input_words"]))
    for token, value in (("ARRAY", offsets["values"]), ("CURSOR", offsets["start"]), ("SEED", offsets["seed"]),
                         ("ROWS", shape[0]), ("COLUMNS", shape[1])):
        worker = worker.replace(token, str(value))
    if metadata["concrete_heap_context"]:
        shutil.copytree(REPOSITORY / "hosts/gpu/src/native_artifact/compact_runtime", folder / "compact_runtime")
        worker = "#![allow(dead_code)]\nmod compact_runtime;\n" + worker
        worker = worker.replace("HEAP_PARAMETER", "heap: *mut c_void").replace(
            "HEAP_SETUP", "let mut heap = compact_runtime::Heap::new();").replace(
            "HEAP_ARGUMENT", "(&mut heap as *mut compact_runtime::Heap).cast()")
    else:
        worker = (worker.replace("HEAP_PARAMETER, ", "").replace("HEAP_ARGUMENT, ", "")
                  .replace("HEAP_SETUP", ""))
    (folder/"probe.rs").write_text(worker)
    run(["rustc", "--edition=2024", "-O", "-C", "link-arg=entry.o", "probe.rs", "-o", "probe"], folder, "link")
    outcome = run(["./probe"], folder, "execute")
    (folder/"probe.stdout").write_text(outcome)
    return outcome


def verify(drivers, where):
    fixtures = {
        "rectangle": ([2, 3], "values[offset / 3u64 + 1u64, offset % 3u64 + 1u64]", "1u64", True),
        "vector": ([1, 6], "values[i]", "1u64", True),
        "skipping": ([1, 6], "values[i]", "2u64", False),
    }
    jobs = [(name, form) for name in fixtures for form in ("original", "decoded")]

    def check(job):
        name, form = job
        shape, access, step, selectable = fixtures[name]
        results = {}
        for label, driver in drivers.items():
            folder = where / name / form / label
            metadata = compile_fixture(driver, folder, shape, access, step, form)
            assert bool(metadata.get("ordered_square_folds")) == (label == "candidate" and selectable)
            if selectable:
                results[label] = replay(folder, metadata, shape)
        if selectable:
            assert results["accepted"] == results["candidate"], (name, form, results)
        records = results.get("accepted", "").splitlines()
        print(name, form, len(records), "matching cases" if selectable else "declines fold", flush=True)
        return "/".join(job), records

    with ThreadPoolExecutor(max_workers=3) as pool:
        report = dict(pool.map(check, jobs))
    write(where/"results.json", report)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    for option in ("accepted", "candidate", "out"):
        parser.add_argument(option, type=Path)
    args = parser.parse_args()
    verify({role: getattr(args, role).resolve()/"candidate-driver" for role in ("accepted", "candidate")},
           args.out.resolve())
