"""Count runtime calls and disassemble the frozen MachSuite optimization Objects."""

from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys


ROOT = Path(__file__).resolve().parent
QUALIFIED = Path("./scratch/partition") / "cases"
EVIDENCE = Path("./frozen-results") / "partition-v1"
PARTITION = json.loads((EVIDENCE / "partition.json").read_bytes())
QUALIFICATION = json.loads((EVIDENCE / "qualification.json").read_bytes())
PAIRS = {
    "backprop": ("new", "backprop"),
    "ellpack": ("new", "ellpack"),
    "md": ("old", "md_kernel"),
    "md-grid": ("new", "md"),
    "merge": ("old", "ms_mergesort"),
    "nw": ("old", "needwun"),
    "radix": ("new", "ss_sort"),
    "spmv": ("old", "spmv"),
    "stencil2d": ("new", "stencil"),
    "stencil3d": ("new", "stencil3d"),
}
OLD = Path("./scratch/holdout/cases")
NEW = Path("./scratch/rest/cases")
SAMPLED = {"radix", "stencil2d", "stencil3d", "merge", "nw", "backprop", "spmv", "ellpack", "md", "md-grid"}

PROFILE_MAIN = r"""
fn replay() {
    let mut bindings = Bindings::new();
    {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        invoke("validation", &mut heap, &bindings, false, EXPECTED);
    }
    println!("profile-ready");
    let until = Instant::now() + std::time::Duration::from_secs(4);
    while Instant::now() < until {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        bindings.restore();
        let packet = prepared_packet(&bindings);
        let mut output = [u64::MAX; OUTPUT_WORDS];
        // The previous validation used this same packet layout and exact Object.
        let status = unsafe {
            active_entry((&mut heap as *mut Heap).cast(), black_box(packet.as_ptr()),
                         black_box(output.as_mut_ptr()))
        };
        assert_eq!(status.status, 0);
        black_box(output);
        heap.discard_private();
    }
}
"""


def digest(file):
    return sha256(file.read_bytes()).hexdigest()


def run(command, path, stem):
    result = subprocess.run(command, cwd=path, capture_output=True, text=True, timeout=90)
    (path / (stem + ".stdout")).write_text(result.stdout)
    (path / (stem + ".stderr")).write_text(result.stderr)
    result.check_returncode()
    return result.stdout


def add_counters(runtime):
    paths = list(runtime.rglob("*.rs"))
    names = []
    pattern = re.compile(r'(pub unsafe extern "C" fn (mech_compact_(?:allocate|free|writable)\w*)\([^{}]*\{)')
    for path in sorted(paths):
        source = path.read_text()

        def counter(match):
            index = len(names)
            names.append(match[2])
            return match[1] + f"\n    #[cfg(runtime_census)]\n    crate::compact_runtime::CENSUS[{index}].fetch_add(1, std::sync::atomic::Ordering::Relaxed);"

        path.write_text(pattern.sub(counter, source))
    assert "mech_compact_writable" in names
    root = runtime / "mod.rs"
    with root.open("a") as stream:
        stream.write(f"""
#[cfg(runtime_census)]
pub static CENSUS: [std::sync::atomic::AtomicU64; {len(names)}] =
    [const {{ std::sync::atomic::AtomicU64::new(0) }}; {len(names)}];
#[cfg(runtime_census)]
pub const CALL_NAMES: [&str; {len(names)}] = {json.dumps(names)};
""")


def audit(name):
    runner = PARTITION["cases"][name]["runner_case"]
    base = QUALIFIED / runner / "original"
    path = ROOT / runner
    path.mkdir()
    for filename in ("entry.o", "packets.rs"):
        shutil.copyfile(base / filename, path / filename)
    expected = QUALIFICATION["cases"][name]["original"]["object_sha256"]
    assert digest(path / "entry.o") == expected
    shutil.copytree(base / "compact_runtime", path / "compact_runtime")
    add_counters(path / "compact_runtime")
    worker = (base / "entry.rs").read_text()
    a = worker.index("    let measure = std::env::args().nth(1)")
    b = worker.index("\n}\n", a)
    worker = worker[:a] + """    if std::env::args().nth(1).as_deref() == Some("profile") {
        replay();
        return;
    }
    let bindings = Bindings::new();
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut storage);
    invoke("check", &mut heap, &bindings, false, EXPECTED);
    #[cfg(runtime_census)]
    for (name, value) in compact_runtime::CALL_NAMES.iter().zip(&compact_runtime::CENSUS) {
        let count = value.load(std::sync::atomic::Ordering::Relaxed);
        if count != 0 { println!("counter {name} {count}"); }
    }""" + worker[b:] + PROFILE_MAIN
    (path / "replay.rs").write_text(worker)
    argv = json.loads((base / "entry-link.json").read_bytes())
    args = ["replay.rs" if arg == "entry.rs" else "census" if arg == "mech-entry" else arg for arg in argv]
    run([*args, "--cfg", "runtime_census"], path, "census-link")
    checked = run(["./census", "check"], path, "census")
    assert "call check 0 0" in checked
    asserted_cells = QUALIFICATION["cases"][name]["checked_output_values"]
    assert f"verified {asserted_cells} " in checked
    counter = {symbol: int(count) for symbol, count in re.findall(r"^counter (\w+) (\d+)$", checked, re.M)}
    if runner in SAMPLED:
        run(["replay" if arg == "census" else arg for arg in args], path, "replay-link")
    run(["xcrun", "llvm-objdump", "-dr", "entry.o"], path, "mech-disassembly")
    location, symbol = PAIRS[runner]
    c = (OLD if location == "old" else NEW) / runner / ("c-entry" if location == "old" else "c-worker")
    run(["xcrun", "llvm-objdump", f"--disassemble-symbols=_{symbol}", c], path, "c-disassembly")
    print(runner, counter, flush=True)
    return runner, {"object_sha256": expected, "c_executable_sha256": digest(c), "c_symbol": symbol,
                    "checked_cells": asserted_cells, "runtime_calls": counter}


if __name__ == "__main__":
    with ThreadPoolExecutor(max_workers=3) as pool:
        summary = dict(pool.map(audit, PARTITION["partitions"]["optimization"]))
    (ROOT / "work-counts.json").write_text(json.dumps(summary, indent=2) + "\n")
