"""Use the frozen Merge Sort inputs to compare sampled Mech and strict C code."""
from argparse import ArgumentParser
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from statistics import median
import json
import shutil

from profile_radix_hot_paths import MECH, SAMPLER, instructions
from recover_workers import CLANG, FROZEN, ROOT, digest, read, run, write

ADAPTER = r"""
void profile_start(void *, size_t, unsigned);
void profile_stage(int);
void profile_end(void);
int main(int argc, char **argv) {
    if (argc != 5) abort();
    struct bench_args_t original = {0}, active = {0};
    load(4, argv[1], &original);
    size_t iterations = strtoull(argv[2], NULL, 10);
    size_t width = strtoull(argv[3], NULL, 10);
    unsigned period = strtoul(argv[4], NULL, 10);
    profile_start((void *)ms_mergesort, width, period);
    for (size_t i = 0; i < iterations; ++i) {
        memcpy(&active, &original, sizeof(active));
        profile_stage(1);
        ms_mergesort(active.a);
        profile_stage(2);
        if (i == 0 && memcmp(active.a, wanted, sizeof(active.a))) abort();
        profile_stage(0);
    }
    profile_end();
}
"""


def build(qualified, size, out):
    case = "merge/" + size
    source = qualified / case / "original"
    frozen = ROOT / "cases" / case
    folder = out / size
    folder.mkdir(parents=True)
    for file in ("entry.o", "packets.rs"):
        shutil.copyfile(source / file, folder / file)
    shutil.copytree(source / "compact_runtime", folder / "compact_runtime")
    assert digest(folder / "entry.o") == read(source / "entry.metadata.json")["object_sha256"]
    entry = (source / "entry.rs").read_text()
    anchor = '#[cfg(not(any(workspace_graph, automatic_storage)))]\nfn main() {'
    assert entry.count(anchor) == 1
    (folder / "entry.rs").write_text(entry.replace(anchor, anchor + "\n    profile_sort();\n    return;")
                                    + MECH.replace("profile_radix", "profile_sort"))
    shutil.copyfile(SAMPLER, folder / "sampler.c")
    values = read(frozen / "typed-fixture.json")["expected"]
    assert all(x == int(x) and -(1 << 31) <= x < (1 << 31) for x in values)
    expected = ", ".join(str(int(x)) for x in values)
    (folder / "profile-c.c").write_text(
        f'#define main frozen_adapter_main\n#include "{frozen / "adapter.c"}"\n#undef main\n'
        + f"static const TYPE wanted[SIZE] = {{{expected}}};\n"
        + ADAPTER
    )
    run([CLANG, *FROZEN["clang_flags"], "-O2", "-c", "sampler.c", "-o", "sampler.o"], folder, "sampler")
    run([*read(source / "entry-link.json"), "-C", "link-arg=sampler.o"], folder, "mech-link")
    c_link = read(frozen / "c-worker-command.json")
    renamed = {"adapter.c": "profile-c.c", "sort.c": str(frozen / "sort.c"),
               "local_support.c": str(frozen / "local_support.c"), "c-worker": "c-profile"}
    run([*(renamed.get(arg, arg) for arg in c_link), "sampler.o"], folder, "c-link")
    assembly = {"mech": instructions(folder, "mech-entry", "mech_compact_closed_v2"),
                "clang": instructions(folder, "c-profile", "ms_mergesort")}
    return folder, frozen, assembly


def profile(folder, frozen, assembly, role, count, period):
    binary = "mech-entry" if role == "mech" else "c-profile"
    args = [] if role == "mech" else [str(frozen / "input.data")]
    label = f"{role}-{period}"
    output = run(["./" + binary, *args, str(count), str(max(assembly) + 4), str(period)], folder, label)
    (folder / (label + ".samples")).write_text(output)
    symbols, PCs = Counter(), Counter()
    for row in output.splitlines():
        stage, hits, pc, _, symbol = row.split(" ", 4)
        if stage == "1":
            address = int(pc)
            symbols["entry" if address in assembly else symbol] += int(hits)
            if address in assembly:
                PCs[address] += int(hits)
    return dict(symbols=symbols, repeats=count, period=period,
                stack_samples=sum(hits for i, hits in PCs.items() if "[sp" in assembly[i][1]),
                hot=[dict(offset=i, count=hits, op=assembly[i][0], operands=assembly[i][1])
                     for i, hits in PCs.most_common(64)])


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("qualified", type=Path)
    cli.add_argument("matched", type=Path)
    cli.add_argument("out", type=Path)
    args = cli.parse_args()
    out = args.out.resolve()
    sizes = ("small", "stock", "large")
    rows = [json.loads(line) for line in (args.matched / "observations.jsonl").read_text().splitlines()]
    with ThreadPoolExecutor(max_workers=3) as pool:
        probes = dict(zip(sizes, pool.map(lambda size: build(args.qualified.resolve(), size, out), sizes)))
    results = {}
    for size in sizes:
        folder, frozen, assembly = probes[size]
        data = [row["time_ns"] for row in rows if row["case"] == "merge/" + size and row["lane"] == "entry"]
        ratios = {}
        for role, period in (("mech", 173), ("clang", 173), ("clang", 277), ("mech", 277)):
            key = "B" if role == "mech" else "C"
            count = max(256, int(1.7e9 / median(row[key] for row in data)))
            outcome = profile(folder, frozen, assembly[role], role, count, period)
            ratios[f"{role}-{period}"] = outcome
            print(size, role, period, outcome["symbols"].most_common(4), flush=True)
        results[size] = ratios
    write(out / "results.json", results)
