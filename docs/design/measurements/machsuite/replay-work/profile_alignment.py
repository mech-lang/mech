"""Sample the exact qualified alignment entries and strict C kernels."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from statistics import median
import json
import shutil

from profile_merge_hot_paths import profile
from profile_radix_hot_paths import MECH, SAMPLER, instructions
from recover_workers import CLANG, FROZEN, ROOT, digest, read, run, write

C_DRIVER = r"""
void profile_start(void *, size_t, unsigned);
void profile_stage(int);
void profile_end(void);
int main(int argc, char **argv) {
    if (argc != 5) abort();
    struct bench_args_t input = {0};
    load(4, argv[1], &input);
    const size_t repeats = strtoull(argv[2], NULL, 10);
    const size_t width = strtoull(argv[3], NULL, 10);
    const unsigned period = strtoul(argv[4], NULL, 10);
    struct private_storage *work = make_workspace();
    profile_start((void *)needwun, width, period);
    for (size_t i = 0; i < repeats; ++i) {
        profile_stage(1);
        needwun(input.seqA, input.seqB, work->a, work->b, work->table, work->ptr);
        profile_stage(2);
        if (i == 0 && (memcmp(work->a, wanted, sizeof work->a) ||
                       memcmp(work->b, wanted + sizeof work->a, sizeof work->b))) abort();
        profile_stage(0);
    }
    profile_end();
    free(work);
}
"""

CHECK = r"""
        if i == 0 {
            let mut at = 0;
            for view in out.chunks_exact(6) {
                let [data, length, capacity, rows, cols, _] =
                    <[u64; 6]>::try_from(view).unwrap();
                assert_eq!(rows.checked_mul(cols), Some(length));
                assert!(capacity >= length);
                let cells = unsafe { slice::from_raw_parts(data as *const u8, length as usize) };
                for &cell in cells {
                    assert_eq!(cell as f64, f64::from_bits(EXPECTED[at]));
                    at += 1;
                }
            }
            assert_eq!(at, EXPECTED.len());
        }
"""


def build(qualified, size, out):
    case = "nw/" + size
    mech = qualified / case / "original"
    c = ROOT / "cases" / case
    folder = out / size
    folder.mkdir(parents=True)
    for file in ("entry.o", "packets.rs"):
        shutil.copyfile(mech / file, folder / file)
    shutil.copytree(mech / "compact_runtime", folder / "compact_runtime")
    shutil.copyfile(SAMPLER, folder / "sampler.c")
    assert digest(folder / "entry.o") == read(mech / "entry.metadata.json")["object_sha256"]
    entry = (mech / "entry.rs").read_text()
    anchor = '#[cfg(not(any(workspace_graph, automatic_storage)))]\nfn main() {'
    assert entry.count(anchor) == 1
    check_start = MECH.index("        let [data, len")
    check_end = MECH.index("        heap.discard_private();")
    driver = (MECH[:check_start] + CHECK + MECH[check_end:]).replace("profile_radix", "profile_alignment")
    (folder / "entry.rs").write_text(entry.replace(anchor, anchor + "\n    profile_alignment();\n    return;") + driver)
    expected = read(c / "typed-fixture.json")["expected"]
    assert all(x == int(x) and 0 <= x < 256 for x in expected)
    wanted = ", ".join(str(int(x)) for x in expected)
    (folder / "profile-c.c").write_text(
        f'#define main frozen_adapter_main\n#include "{c / "adapter.c"}"\n#undef main\n'
        + f"static const unsigned char wanted[] = {{{wanted}}};\n"
        + C_DRIVER
    )
    run([CLANG, *FROZEN["clang_flags"], "-O2", "-c", "sampler.c", "-o", "sampler.o"], folder, "sampler")
    run([*read(mech / "entry-link.json"), "-C", "link-arg=sampler.o"], folder, "mech-link")
    overrides = {"adapter.c": "profile-c.c", "nw.c": str(c / "nw.c"),
                 "local_support.c": str(c / "local_support.c"), "c-worker": "c-profile"}
    command = [overrides.get(x, x) for x in read(c / "c-worker-command.json")]
    run([*command, "sampler.o"], folder, "c-link")
    assembly = {"mech": instructions(folder, "mech-entry", "mech_compact_closed_v2"),
                "clang": instructions(folder, "c-profile", "needwun")}
    return folder, c, assembly


def sample(qualified, matched, out):
    sizes = ("small", "stock", "large")
    rows = [json.loads(line) for line in (matched / "observations.jsonl").read_text().splitlines()]
    with ThreadPoolExecutor(max_workers=3) as threads:
        probes = dict(zip(sizes, threads.map(lambda size: build(qualified, size, out), sizes)))
    report = {}
    for size in sizes:
        folder, frozen, assembly = probes[size]
        data = [row["time_ns"] for row in rows if row["case"] == "nw/" + size and row["lane"] == "entry"]
        outcomes = {}
        for role, period in (("mech", 173), ("clang", 173), ("clang", 277), ("mech", 277)):
            key = "B" if role == "mech" else "C"
            iterations = max(256, int(1.2e9 / median(row[key] for row in data)))
            outcome = profile(folder, frozen, assembly[role], role, iterations, period)
            outcomes[f"{role}-{period}"] = outcome
            print(size, role, period, outcome["symbols"].most_common(4), flush=True)
        report[size] = outcomes
    write(out / "results.json", report)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    for name in ("qualified", "matched", "out"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    sample(args.qualified.resolve(), args.matched.resolve(), args.out.resolve())
