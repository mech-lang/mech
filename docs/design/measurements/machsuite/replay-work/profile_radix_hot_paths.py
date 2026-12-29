"""Sample the unchanged native Radix routines with their frozen inputs."""
from argparse import ArgumentParser
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
import shutil

from recover_workers import CLANG, FROZEN, REPOSITORY, ROOT, digest, read, run, write

SAMPLER = REPOSITORY / "hosts/gpu/tests/fixtures/polybench/qualification/compact-symmetric-products/profile/sampler.c"
OBJDUMP = str(Path(CLANG).with_name("llvm-objdump"))

MECH = r'''
unsafe extern "C" {
    fn profile_start(code: *const c_void, width: usize, period: u32);
    fn profile_stage(stage: i32);
    fn profile_end();
}
fn profile_radix() {
    let args: Vec<_> = std::env::args().skip(1).map(|x| x.parse::<usize>().unwrap()).collect();
    let [iterations, width, period] = args.try_into().unwrap();
    let bindings = Bindings::new();
    let packet = prepared_packet(&bindings);
    unsafe { profile_start(active_entry as *const c_void, width, period as u32) };
    for i in 0..iterations {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let mut out = [u64::MAX; OUTPUT_WORDS];
        unsafe { profile_stage(1) };
        let status = unsafe { active_entry((&mut heap as *mut Heap).cast(), packet.as_ptr(), out.as_mut_ptr()) };
        unsafe { profile_stage(2) };
        assert_eq!(status.status, 0);
        let [data, len, _, _, _, _] = out;
        assert_eq!(len as usize, EXPECTED.len());
        if i == 0 {
            let data = unsafe { slice::from_raw_parts(data as *const i64, len as usize) };
            assert!(data.iter().zip(EXPECTED).all(|(&value, &bits)| value as f64 == f64::from_bits(bits)));
        }
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
        unsafe { profile_stage(0) };
    }
    unsafe { profile_end() };
}
'''

STRICT = r'''
void profile_start(void *, size_t, unsigned);
void profile_stage(int);
void profile_end(void);
int main(int argc, char **argv) {
    if (argc != 5) abort();
    struct bench_args_t initial = {0}, data = {0};
    load(4, argv[1], &initial);
    size_t iterations = strtoull(argv[2], NULL, 10);
    size_t width = strtoull(argv[3], NULL, 10);
    unsigned period = strtoul(argv[4], NULL, 10);
    struct private_storage *work = make_workspace();
    profile_start((void *)ss_sort, width, period);
    for (size_t i = 0; i < iterations; ++i) {
        memcpy(&data, &initial, sizeof(data));
        profile_stage(1);
        ss_sort(data.a, work->other, work->bucket, work->sums);
        profile_stage(2);
        if (i == 0 && memcmp(data.a, wanted, sizeof(data.a))) abort();
        profile_stage(0);
    }
    profile_end();
    free(work);
}
'''


def instructions(directory, binary, symbol):
    raw = run([OBJDUMP, "-d", f"--disassemble-symbols=_{symbol}", binary], directory, binary + "-objdump")
    (directory / (binary + ".asm")).write_text(raw)
    # Whitespace after zero-operand instructions must stay on the same line.
    entries = re.findall(r"(?m)^[ \t]*([0-9a-f]+):[ \t]+[0-9a-f]{8}[ \t]+(\S+)[ \t]*(.*)$", raw)
    assert len(entries) == len(re.findall(r"(?m)^[ \t]*[0-9a-f]+:", raw))
    origin = int(entries[0][0], 16)
    return {int(pc, 16) - origin: (op, operand) for pc, op, operand in entries}


def build(qualified, size, out):
    folder = out / size
    folder.mkdir(parents=True)
    case = f"radix/{size}"
    mech = qualified / case / "original"
    c = ROOT / "cases" / case
    for file in ("entry.o", "packets.rs"):
        shutil.copyfile(mech / file, folder / file)
    shutil.copytree(mech / "compact_runtime", folder / "compact_runtime")
    shutil.copyfile(SAMPLER, folder / "sampler.c")
    assert digest(folder / "entry.o") == read(mech / "entry.metadata.json")["object_sha256"]
    entry = (mech / "entry.rs").read_text()
    anchor = '#[cfg(not(any(workspace_graph, automatic_storage)))]\nfn main() {'
    assert entry.count(anchor) == 1
    (folder / "entry.rs").write_text(entry.replace(anchor, anchor + "\n    profile_radix();\n    return;") + MECH)
    values = read(c / "typed-fixture.json")["expected"]
    assert all(x == int(x) and -(1 << 31) <= x < 1 << 31 for x in values)
    expected = ", ".join(str(int(x)) for x in values)
    (folder / "profile-c.c").write_text(
        f'#define main frozen_adapter_main\n#include "{c / "adapter.c"}"\n#undef main\n'
        + f"static const int wanted[SIZE] = {{{expected}}};\n"
        + STRICT
    )
    run([CLANG, *FROZEN["clang_flags"], "-O2", "-c", "sampler.c", "-o", "sampler.o"], folder, "sampler")
    link = read(mech / "entry-link.json")
    run([*link, "-C", "link-arg=sampler.o"], folder, "mech-link")
    c_link = read(c / "c-worker-command.json")
    overrides = {"adapter.c": "profile-c.c", "sort.c": str(c / "sort.c"),
                 "local_support.c": str(c / "local_support.c"), "c-worker": "c-profile"}
    run([*(overrides.get(arg, arg) for arg in c_link), "sampler.o"], folder, "c-link")
    return folder, c


def profile(folder, c, role, period):
    binary, routine = ("mech-entry", "mech_compact_closed_v2") if role == "mech" else ("c-profile", "ss_sort")
    asm = instructions(folder, binary, routine)
    repeat = ["8000"] if role == "mech" else [str(c / "input.data"), "65000"]
    tag = f"{role}-{period}"
    result = run(["./" + binary, *repeat, str(max(asm) + 4), str(period)], folder, tag)
    (folder / (tag + ".samples")).write_text(result)
    samples = Counter()
    inside = Counter()
    for row in result.splitlines():
        stage, count, pc, _, symbol = row.split(" ", 4)
        if stage == "1":
            samples["entry" if int(pc) in asm else symbol] += int(count)
            if int(pc) in asm:
                inside[int(pc)] += int(count)
    return dict(
        symbols=samples,
        samples=sum(samples.values()),
        stack_samples=sum(count for pc, count in inside.items() if "[sp" in asm[pc][1]),
        hot=[dict(offset=pc, count=count, op=asm[pc][0], operands=asm[pc][1])
             for pc, count in inside.most_common(45)],
    )


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("qualified", type=Path)
    cli.add_argument("out", type=Path)
    cli.add_argument("--size", action="append", choices=("small", "stock", "large"))
    args = cli.parse_args()
    sizes = args.size or ("small", "stock", "large")
    args.out.mkdir()
    with ThreadPoolExecutor(max_workers=3) as pool:
        builds = dict(zip(sizes, pool.map(lambda size: build(args.qualified.resolve(), size, args.out), sizes)))
    outcomes = {}
    for size in sizes:
        results = {}
        for role, period in (("mech", 173), ("clang", 173), ("clang", 277), ("mech", 277)):
            results[f"{role}-{period}"] = profile(*builds[size], role, period)
            row = results[f"{role}-{period}"]
            print(size, role, period, row["samples"], row["symbols"].most_common(4), flush=True)
        outcomes[size] = results
    write(args.out / "results.json", outcomes)
