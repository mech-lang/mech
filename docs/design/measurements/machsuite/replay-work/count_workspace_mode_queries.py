"""Count actual workspace-mode queries in qualified original and decoded calls."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from shutil import copyfile, copytree
import sys

from recover_workers import digest, read, run, write

stem = sys.argv[1]
out = Path(stem + "-workspace-query-census")
qual = Path(stem + "-qualified")
source = 'pub extern "C" fn mech_compact_requires_source_allocations(context: &Heap<\'_>) -> u64 {'
atomic = 'std::sync::atomic'
anchor = '        invoke(label, &mut heap, &bindings, timed, EXPECTED);'


def count(case):
    size, form = case
    original = qual / "backprop" / size / form
    folder = out / size / form
    folder.mkdir(parents=True)
    for name in ("entry.o", "packets.rs"):
        copyfile(original / name, folder / name)
    copytree(original / "compact_runtime", folder / "compact_runtime")
    runtime = folder / "compact_runtime/mod.rs"
    code = runtime.read_text()
    assert code.count(source) == 1
    code = code.replace(
        "#[unsafe(no_mangle)]\n" + source,
        f"pub(crate) static WORKSPACE_QUERIES: {atomic}::AtomicUsize = {atomic}::AtomicUsize::new(0);\n"
        + "#[unsafe(no_mangle)]\n" + source
        + f"\n    WORKSPACE_QUERIES.fetch_add(1, {atomic}::Ordering::Relaxed);"
    )
    runtime.write_text(code)
    main = (original / "entry.rs").read_text()
    assert main.count(anchor) == 1
    main = main.replace(
        anchor, anchor + '\n        println!("mode count {}", '
        + f'compact_runtime::WORKSPACE_QUERIES.swap(0, {atomic}::Ordering::Relaxed));'
    )
    (folder / "entry.rs").write_text(main)
    run(read(original / "entry-link.json"), folder, "link")
    stdout = run(["./mech-entry", "check"], folder, "count")
    (folder / "count.stdout").write_text(stdout)
    counts = [int(line.split()[-1]) for line in stdout.splitlines() if line.startswith("mode count ")]
    assert len(counts) == 2 and counts[0] == counts[1]
    assert digest(folder / "entry.o") == digest(original / "entry.o")
    print(size, form, counts[0], flush=True)
    return "/".join(case), dict(mode_queries=counts[0], object_sha256=digest(folder / "entry.o"),
                               worker_sha256=digest(folder / "mech-entry"), counts=counts)


with ThreadPoolExecutor(max_workers=3) as pool:
    write(out / "results.json", dict(pool.map(count, [
        (size, form) for size in ("small", "stock", "large") for form in ("original", "decoded")
    ])))
