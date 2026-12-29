"""Link compact scalar math Objects and run platform-ABI and IEEE edge checks."""

from pathlib import Path
import subprocess

from qualify_math_benchmarks import EXAMPLE, ROOT, checked, digest, load, save


TEST = r"""
#[repr(C)]
#[derive(Debug)]
struct Status { status: u32, origin: u32 }

unsafe extern "C" {
    fn mech_compact_closed_v1(input: *const u64, output: *mut u64) -> Status;
}

fn main() {
    let op = OPERATION;
    for value in [
        -f64::INFINITY, -1000.0, -1.5, -0.0, 0.0, 0.375,
        709.0, 710.0, f64::MAX, f64::INFINITY, f64::NAN,
    ] {
        let got_value = std::hint::black_box(value);
        let mut result = u64::MAX;
        let status = unsafe { mech_compact_closed_v1(&got_value.to_bits(), &mut result) };
        assert_eq!((status.status, status.origin), (0, 0));
        let expected = op(got_value);
        if expected.is_nan() {
            assert!(f64::from_bits(result).is_nan());
        } else {
            assert_eq!(result, expected.to_bits(), "{value:?}");
        }
    }
}
"""

def run():
    root = ROOT / "scalar-edges"
    results = {}
    for operation in ("sin", "cos", "exp"):
        parent = root / operation
        parent.mkdir(parents=True)
        source = parent / "main.mec"
        source.write_text(f"+> math\nmath/{operation}(value<f64>)\n")
        values = parent / "inputs.json"
        values.write_text('{"value":0.375}\n')
        results[operation] = {}
        for name in ("original", "decoded"):
            variant = parent / name
            variant.mkdir()
            mode = "emit-compact" if name == "original" else "emit-compact-decoded"
            emitted = checked([EXAMPLE, source, values, "0", f"{mode}=entry.o"], variant, "emit")
            obj = variant / "entry.o"
            assert obj.is_file(), emitted
            metadata = load(variant / "entry.metadata.json")
            assert metadata["input_words"] == metadata["output_words"] == 1
            assert not metadata["concrete_heap_context"]
            assert metadata["object_sha256"] == digest(obj)
            imports = subprocess.check_output(["nm", "-u", obj], text=True)
            assert imports.strip() == f"_{operation}", imports
            test = TEST.replace("mech_compact_closed_v1", metadata["symbol"])
            (variant / "test.rs").write_text(test.replace("OPERATION", f"f64::{operation}"))
            checked(["rustc", "--edition=2024", "-C", "opt-level=3", "-C",
                     "link-arg=entry.o", "test.rs", "-o", "test"], variant, "link")
            checked(["./test"], variant, "check")
            results[operation][name] = {"checks": 11, "object_sha256": digest(obj), "imports": imports.split()}
        print(operation, "22 scalar edge checks passed", flush=True)
    save(root / "results.json", results)


if __name__ == "__main__":
    run()
