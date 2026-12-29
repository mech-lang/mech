"""Check selected reads, first errors, intervening writes and branch joins."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shutil

from recover_workers import REPOSITORY, read, run, write

SELECT = """#Select(values<[i64]:1,6>, lo<u64>, hi<u64>) => <i64>
  | :Start
  | :Done(x<i64>).
#Select(values, lo, hi) -> :Start
  :Start -> {
        right := values[hi] < values[lo]
        chosen := (right? | true => values[hi] | false => values[lo])
      } -> :Done(chosen)
  :Done(x) => x.
#Select(values<[i64]:1,6>, lo<u64>, hi<u64>)
"""

MUTATE = """#Select(values<[i64]:1,6>, lo<u64>, hi<u64>) => <i64>
  | :Start
  | :Done(x<i64>).
#Select(values, lo, hi) -> :Start
  :Start -> {
        ~scratch := values
        right := scratch[hi] < scratch[lo]
        scratch[lo] = 900i64
        chosen := (right? | true => scratch[hi] | false => scratch[lo])
      } -> :Done(chosen)
  :Done(x) => x.
#Select(values<[i64]:1,6>, lo<u64>, hi<u64>)
"""

JOIN = """#Select(values<[i64]:1,6>, lo<u64>, hi<u64>) => <i64>
  | :Start
  | :Done(x<i64>).
#Select(values, lo, hi) -> :Start
  :Start -> {
        first := (lo == hi? | true => values[hi] | false => 12i64)
        result := first + values[hi]
      } -> :Done(result)
  :Done(x) => x.
#Select(values<[i64]:1,6>, lo<u64>, hi<u64>)
"""

HARNESS = r"""
use std::ffi::c_void;
#[repr(C)]
struct NativeStatus { status: u64, origin: u64 }
unsafe extern "C" {
    fn SYMBOL(HEAP_PARAMETER, input: *const u64, output: *mut u64) -> NativeStatus;
}
fn main() {
    let values: [i64; 6] = [10, 90, -5, i64::MIN, 90, i64::MAX];
    for (length, lo, hi) in [(6, 1, 2), (6, 2, 1), (6, 2, 5), (6, 2, 2), (6, 4, 6),
                              (6, 0, 3), (6, 3, 0), (6, 7, 9), (6, 1, u64::MAX),
                              (3, 2, 4), (3, 4, 2), (0, 1, 1), (6, 1, 1)] {
        let mut input = [0u64; INPUT_WORDS];
        input[ARRAY..ARRAY + 6].copy_from_slice(&[values.as_ptr() as u64, length, 6, 1, 6, 0]);
        input[LOW] = lo;
        input[HIGH] = hi;
        let mut output = [u64::MAX; 1];
        HEAP_INIT
        let result = unsafe { SYMBOL(HEAP_ARGUMENT, input.as_ptr(), output.as_mut_ptr()) };
        if result.status != 0 {
            assert_eq!(output[0], u64::MAX);
        }
        println!("{length} {lo} {hi} {} {} {:016x}", result.status, result.origin, output[0]);
    }
}
"""


def probe(driver, fixture, form, where, expected_reuses):
    where.mkdir(parents=True)
    (where / "main.mec").write_text(fixture)
    write(where / "inputs.json", dict(values=dict(shape=[1, 6], element="i64", values=[1, 2, 3, 4, 5, 6]),
                                      lo=dict(u64=1), hi=dict(u64=2)))
    mode = "emit-compact" if form == "original" else "emit-compact-decoded"
    result = json.loads(run([str(driver), "main.mec", "inputs.json", "0", mode + "=entry.o"], where, "compile"))
    assert result["status"] == "ok", result
    diagnostics = (where / "compile.stderr").read_text()
    assert ("compact checked scalar reads reused" in diagnostics) == expected_reuses, diagnostics
    metadata = read(where / "entry.metadata.json")
    offsets = {bytes.fromhex(item["name"].removeprefix("mech-source-input-")).decode(): str(item["input_offset"])
               for item in metadata["inputs"]}
    assert metadata["output_words"] == 1
    code = HARNESS.replace("SYMBOL", metadata["symbol"]).replace("INPUT_WORDS", str(metadata["input_words"]))
    for label, name in (("ARRAY", "values"), ("LOW", "lo"), ("HIGH", "hi")):
        code = code.replace(label, offsets[name])
    if metadata["concrete_heap_context"]:
        shutil.copytree(REPOSITORY / "hosts/gpu/src/native_artifact/compact_runtime", where / "compact_runtime")
        code = "#![allow(dead_code)]\nmod compact_runtime;\n" + code
        code = code.replace("HEAP_PARAMETER", "heap: *mut c_void").replace(
            "HEAP_INIT", "let mut heap = compact_runtime::Heap::new();").replace(
            "HEAP_ARGUMENT", "(&mut heap as *mut compact_runtime::Heap).cast()")
    else:
        code = code.replace("HEAP_PARAMETER, ", "").replace("HEAP_ARGUMENT, ", "").replace("HEAP_INIT", "")
    (where / "probe.rs").write_text(code)
    run(["rustc", "--edition=2024", "-O", "-C", "link-arg=entry.o", "probe.rs", "-o", "probe"], where, "link")
    report = run(["./probe"], where, "execute").splitlines()
    write(where / "outcomes.json", report)
    return report


def verify(before, after, out):
    fixtures = {"selection": (SELECT, True), "mutation": (MUTATE, False), "join": (JOIN, False)}

    def check(case):
        name, form = case
        source, eligible = fixtures[name]
        a = probe(before, source, form, out / name / form / "before", False)
        b = probe(after, source, form, out / name / form / "after", eligible)
        assert a == b, (name, form, a, b)
        print(name, form, len(b), "identical outcomes", flush=True)
        return "/".join(case), b

    cases = [(name, form) for name in fixtures for form in ("original", "decoded")]
    with ThreadPoolExecutor(max_workers=3) as pool:
        write(out / "results.json", dict(pool.map(check, cases)))


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for label in ("baseline", "candidate", "out"):
        cli.add_argument(label, type=Path)
    args = cli.parse_args()
    verify(args.baseline.resolve()/"candidate-driver", args.candidate.resolve()/"candidate-driver", args.out.resolve())
