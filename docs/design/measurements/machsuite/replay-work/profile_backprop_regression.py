"""Attribute the Backprop regression in the equal-placement native objects."""
from argparse import ArgumentParser
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path
import shutil
import subprocess

from check_sparse_placement import entry_address
from profile_radix_hot_paths import SAMPLER, instructions
from recover_workers import CLANG, FROZEN, ROOT, digest, read, run, write

EXPERIMENT = ROOT / "projected-owners-matched"
OUT = ROOT / "projected-owners-backprop-profile"
FOLD = "mech_compact_ordered_square_fold"
DRIVER = r"""
unsafe extern "C" {
    fn profile_start(code: *const c_void, width: usize, period: u32);
    fn profile_stage(stage: i32);
    fn profile_end();
}

fn profile_training() {
    let args: Vec<_> = std::env::args().skip(1).map(|field| field.parse::<usize>().unwrap()).collect();
    let [iterations, width, period] = args.try_into().unwrap();
    let mut bindings = Bindings::new();
    unsafe { profile_start(active_entry as *const c_void, width, period as u32) };
    for i in 0..iterations {
        let mut owners = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut owners);
        let mut output = [u64::MAX; OUTPUT_WORDS];
        bindings.restore();
        let packet = prepared_packet(&bindings);
        unsafe { profile_stage(1) };
        let result = unsafe { active_entry((&mut heap as *mut Heap).cast(), packet.as_ptr(), output.as_mut_ptr()) };
        unsafe { profile_stage(2) };
        assert_eq!(result.status, 0);
        if i == 0 {
            inspect(&output, EXPECTED);
        }
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
        unsafe { profile_stage(0) };
    }
    unsafe { profile_end() };
}
"""


def code_ranges(where):
    root = instructions(where, "mech-entry", "mech_compact_closed_v2")
    binary = where / "mech-entry"
    nm = Path(CLANG).with_name("llvm-nm")
    symbols = subprocess.check_output([nm, "-n", binary], text=True)
    match = [line for line in symbols.splitlines() if line.endswith(" _" + FOLD)]
    if not match:
        return root, {}
    assert len(match) == 1
    base = int(match[0].split()[0], 16) - entry_address(binary)
    assert base > max(root)
    (where / "mech-entry.asm").replace(where / "root.asm")
    fold = instructions(where, "mech-entry", FOLD)
    (where / "mech-entry.asm").replace(where / "fold.asm")
    return root, {base + offset: asm for offset, asm in fold.items()}


def link(actor, where):
    if (where / "mech-entry").is_file():
        assert digest(where / "entry.o") == actor["object_sha256"]
        assert entry_address(where / "mech-entry") == actor["entry_address"]
        return code_ranges(where)
    source = Path(actor["path"])
    where.mkdir(parents=True)
    for file in ("entry.o", "packets.rs", "placement.o", "order.txt"):
        shutil.copyfile(source / file, where / file)
    shutil.copytree(source / "compact_runtime", where / "compact_runtime")
    assert digest(where / "entry.o") == actor["object_sha256"]
    source_code = (source / "entry.rs").read_text()
    anchor = "#[cfg(not(any(workspace_graph, automatic_storage)))]\nfn main() {"
    assert source_code.count(anchor) == 1
    (where / "entry.rs").write_text(source_code.replace(anchor, anchor + "\n    profile_training();\n    return;") + DRIVER)
    shutil.copyfile(SAMPLER, where / "sampler.c")
    run([CLANG, *FROZEN["clang_flags"], "-O2", "-c", "sampler.c", "-o", "sampler.o"], where, "sampler")
    run([*read(source / "link.json"), "-C", "link-arg=sampler.o"], where, "link")
    assert entry_address(where / "mech-entry") == actor["entry_address"]
    return code_ranges(where)


def profile(actor, where, assembly, repeats, period):
    root, fold = assembly
    assembly = root | fold
    label = f"samples-{period}"
    stdout = run(["./mech-entry", str(repeats), str(max(assembly) + 4), str(period)], where, label)
    (where / (label + ".txt")).write_text(stdout)
    words = [line.split()[1] for line in stdout.splitlines() if line.startswith("word ")]
    assert sha256(bytes.fromhex("".join(words))).hexdigest() == actor["output_sha256"]
    PCs, symbols = Counter(), Counter()
    for line in stdout.splitlines():
        if not line.split(" ", 1)[0].isdigit():
            continue
        phase, count, pc, _, symbol = line.split(" ", 4)
        if phase == "1":
            point = int(pc)
            scope = "ordered fold" if point in fold else "entry" if point in root else symbol
            symbols[scope] += int(count)
            if point in assembly:
                PCs[point] += int(count)
    return dict(symbols=symbols, repeats=repeats, period=period,
                stack_samples=sum(count for point, count in PCs.items() if "[sp" in assembly[point][1]),
                hot=[dict(offset=address, count=samples, op=assembly[address][0], operands=assembly[address][1])
                     for address, samples in PCs.most_common(64)])


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("--plan", type=Path, default=EXPERIMENT / "plan.json")
    cli.add_argument("--out", type=Path, default=OUT)
    cli.add_argument("--size", action="append", choices=("small", "stock"))
    args = cli.parse_args()
    plan = read(args.plan)["actors"]["entry"]
    OUT = args.out.resolve()
    repeats_by_size = {"small": 4400, "stock": 1200}
    repetitions = {size: repeats_by_size[size] for size in args.size or repeats_by_size}
    jobs = {(size, role): plan[f"backprop/{size}"][role] for size in repetitions for role in "AB"}
    with ThreadPoolExecutor(max_workers=3) as pool:
        variants = dict(zip(jobs, pool.map(lambda key: link(jobs[key], OUT.joinpath(*key)), jobs)))
    findings = {}
    for size, repeats in repetitions.items():
        for role, period in (("A", 173), ("B", 173), ("B", 277), ("A", 277)):
            key = (size, role)
            record = profile(jobs[key], OUT.joinpath(*key), variants[key], repeats, period)
            print(size, role, period, record["symbols"].most_common(4), record["stack_samples"], flush=True)
            findings[f"{size}/{role}/{period}"] = record
    write(OUT / "results.json", findings)
