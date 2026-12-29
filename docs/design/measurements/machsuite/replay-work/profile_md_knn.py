"""Sample exact qualified MD KNN objects and verify the sampled outputs."""

from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from statistics import median
import json
import shutil

from profile_backprop_regression import DRIVER, profile as profile_mech
from profile_radix_hot_paths import SAMPLER, instructions
from recover_workers import CLANG, FROZEN, ROOT, digest, read, run, write

C_DRIVER = r"""
void profile_start(void *, size_t, unsigned);
void profile_stage(int);
void profile_end(void);
int main(int argc, char **argv) {
    if (argc != 5) abort();
    struct bench_args_t data;
    load(4, argv[1], &data);
    const size_t repeats = strtoull(argv[2], NULL, 10);
    const size_t width = strtoull(argv[3], NULL, 10);
    const unsigned period = strtoul(argv[4], NULL, 10);
    profile_start((void *)md_kernel, width, period);
    for (size_t i = 0; i < repeats; ++i) {
        profile_stage(1);
        md_kernel(data.force_x,data.force_y,data.force_z,data.position_x,data.position_y,data.position_z,data.NL);
        profile_stage(2);
        if (i == 0) dump_outputs(&data, 0);
        profile_stage(0);
    }
    profile_end();
}
"""


def build(qualified, out, size):
    case = "md/" + size
    source = qualified / case / "original"
    frozen = ROOT / "cases" / case
    folder = out / size
    folder.mkdir(parents=True)
    for name in ("entry.o", "packets.rs"):
        shutil.copyfile(source / name, folder / name)
    shutil.copytree(source / "compact_runtime", folder / "compact_runtime")
    shutil.copyfile(SAMPLER, folder / "sampler.c")
    receipt = read(qualified / case / "qualification.json")["original"]
    assert digest(folder / "entry.o") == receipt["object_sha256"]
    entry = (source / "entry.rs").read_text()
    anchor = '#[cfg(not(any(workspace_graph, automatic_storage)))]\nfn main() {'
    assert entry.count(anchor) == 1
    (folder / "entry.rs").write_text(
        entry.replace(anchor, anchor + "\n    profile_grid();\n    return;")
        + DRIVER.replace("profile_training", "profile_grid"))
    (folder / "profile-c.c").write_text(
        f'#define main frozen_adapter_main\n#include "{frozen / "adapter.c"}"\n#undef main\n'
        + C_DRIVER)
    run([CLANG, *FROZEN["clang_flags"], "-O2", "-c", "sampler.c", "-o", "sampler.o"], folder, "sampler")
    run([*read(source / "entry-link.json"), "-C", "link-arg=sampler.o"], folder, "mech-link")
    remap = {"adapter.c": "profile-c.c", "md.c": str(frozen / "md.c"),
             "local_support.c": str(frozen / "local_support.c"), "c-worker": "c-profile"}
    c_link = read(frozen / "c-worker-command.json")
    run([*(remap.get(arg, arg) for arg in c_link), "sampler.o"], folder, "c-link")
    import re
    from profile_radix_hot_paths import OBJDUMP
    original=run([OBJDUMP,'-d','--disassemble-symbols=_md_kernel',str(frozen/'c-worker')],folder,'frozen-objdump')
    sampled=run([OBJDUMP,'-d','--disassemble-symbols=_md_kernel','c-profile'],folder,'profile-objdump')
    (folder/'frozen-c.asm').write_text(original)
    def code(text):
        return re.findall(r'(?m)^[ \t]*[0-9a-f]+:[ \t]+([0-9a-f]{8})[ \t]+',text)
    assert code(original)==code(sampled) and len(code(original))>10
    return (folder, frozen, receipt, instructions(folder, "mech-entry", "mech_compact_closed_v2"),
            instructions(folder, "c-profile", "md_kernel"))


def profile_c(folder, frozen, assembly, repeats, period):
    label = f"clang-{period}"
    output = run(["./c-profile", str(frozen / "input.data"), str(repeats),
                  str(max(assembly) + 4), str(period)], folder, label)
    (folder / (label + ".samples")).write_text(output)
    first, *rows = output.splitlines()
    result = json.loads(first)
    assert result == {"elapsed_ns": 0, "values": read(frozen / "typed-fixture.json")["expected"]}
    counts = {}
    outside = {}
    for row in rows:
        stage, count, pc, _, symbol = row.split(" ", 4)
        if stage == "1":
            address = int(pc)
            if address in assembly:
                counts[address] = counts.get(address, 0) + int(count)
            else:
                outside[symbol] = outside.get(symbol, 0) + int(count)
    return dict(
        symbols=dict(outside, entry=sum(counts.values())),
        stack_samples=sum(n for address, n in counts.items() if "[sp" in assembly[address][1]),
        hot=[dict(offset=address, count=n, op=assembly[address][0], operands=assembly[address][1])
             for address, n in sorted(counts.items(), key=lambda item: item[1], reverse=True)[:64]],
        repeats=repeats, period=period,
    )


def sample(qualified, matched, out):
    sizes = ("small", "stock", "large")
    observations = [json.loads(line) for line in (matched / "observations.jsonl").read_text().splitlines()]
    timing = read(matched / "plan.json")["actors"]["entry"]
    with ThreadPoolExecutor(max_workers=3) as pool:
        jobs = list(pool.map(lambda size: build(qualified, out, size), sizes))
    results = {}
    for size, (folder, frozen, receipt, mech, clang) in zip(sizes, jobs):
        case = "md/" + size
        expected = receipt["qualified"]["entry"]
        timed = timing[case]["B"]
        if timed["binary_sha256"] != expected["binary_sha256"]:
            assert digest(Path(timed["path"]) / "entry.o") == receipt["object_sha256"]
            assert timed["output_sha256"] == expected["output_sha256"]
        samples = [r["time_ns"] for r in observations if r["case"] == case and r["lane"] == "entry"]
        found = {}
        for name, role, period in (("mech","B",173), ("clang","C",173), ("clang","C",277), ("mech","B",277)):
            repeats = max(256, int(1.2e9 / median(s[role] for s in samples)))
            if name == "mech":
                row = profile_mech(expected, folder, (mech, {}), repeats, period)
            else:
                row = profile_c(folder, frozen, clang, repeats, period)
            found[f"{name}-{period}"] = row
            print(size, name, period, row["symbols"], row["stack_samples"], flush=True)
        results[size] = dict(object_sha256=receipt["object_sha256"], samples=found)
    write(out / "results.json", results)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for name in ("qualified", "matched", "out"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    sample(args.qualified.resolve(), args.matched.resolve(), args.out.resolve())
