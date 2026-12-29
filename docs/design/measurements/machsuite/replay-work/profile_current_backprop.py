"""Sample current Backprop and the strict C reference at each input size."""
from collections import Counter
import json
from pathlib import Path
import sys

from attribute_window import decode, loops
from audit_deinterleaved_halfword_packs import disassemble
from check_sparse_placement import PAGE, entry_address, worker
from profile_backprop_regression import link, profile
from recover_workers import digest, expected, read, run, write

C_DRIVER = r"""
void profile_start(void *, size_t, unsigned);
void profile_stage(int);
void profile_end(void);
int main(int argc, char **argv) {
    if (argc != 5) abort();
    struct bench_args_t *initial = calloc(1, sizeof *initial);
    struct bench_args_t *data = malloc(sizeof *data);
    if (!initial || !data) abort();
    load(4, argv[1], initial);
    const size_t iterations = strtoull(argv[2], NULL, 10);
    const size_t width = strtoull(argv[3], NULL, 10);
    const unsigned period = strtoul(argv[4], NULL, 10);
    profile_start((void *)backprop, width, period);
    for (size_t k = 0; k < iterations; ++k) {
        memcpy(data, initial, sizeof *data);
        profile_stage(1);
        backprop(data->weights1, data->weights2, data->weights3, data->biases1,
                 data->biases2, data->biases3, data->training_data, data->training_targets);
        profile_stage(2);
        if (k == 0) dump_outputs(data, 0);
        profile_stage(0);
    }
    profile_end();
    free(data);
    free(initial);
    return 0;
}
"""


def capture_c(actor, c, where):
    frozen = Path(actor["path"], actor["binary"])
    assert digest(frozen) == actor["binary_sha256"]
    wrapper = where / "profile-c.c"
    wrapper.write_text(f'#define main frozen_adapter_main\n#include "{c / "adapter.c"}"\n#undef main\n'
                       + C_DRIVER)
    replacements = {"backprop.c": str(c / "backprop.c"),
                    "local_support.c": str(c / "local_support.c"),
                    "adapter.c": wrapper.name, "c-worker": "c-profile"}
    command = read(c / "c-worker-command.json")
    run([*(replacements.get(arg, arg) for arg in command), "sampler.o"], where, "c-link")
    reference = disassemble(frozen, "_backprop")
    built = disassemble(where / "c-profile", "_backprop")
    (where / "c-worker.asm").write_text(reference)
    (where / "c-profile.asm").write_text(built)
    a, b = decode(reference), decode(built)
    assert [(pc, op) for pc, (op, _) in a.items()] == [(pc, op) for pc, (op, _) in b.items()]
    changes = [dict(offset=pc, op=op, reference=args, profile=b[pc][1])
               for pc, (op, args) in a.items() if args != b[pc][1]]
    assert all(row["op"] in ("adrp", "adr", "add", "b", "bl", "cbz", "cbnz", "tbz", "tbnz", "ldr")
               or row["op"].startswith("b.") for row in changes), changes
    return b, changes


def raw_counts(text):
    counts = Counter()
    names = Counter()
    for line in text.splitlines():
        parts = line.split(" ", 4)
        if len(parts) != 5 or parts[0] != "1":
            continue
        _, count, pc, _, name = parts
        counts[int(pc)] += int(count)
        names[name] += int(count)
    assert sum(counts.values()) > 100
    return counts, names


def top_loops(asm, counts, origin=0):
    rows = []
    for start, end, ops in loops(asm):
        hits = sum(counts.get(origin + pc, 0) for pc in range(start, end + 4, 4))
        if hits >= 10 and (ops["fmul"] or ops["fmul.2d"] or ops["fadd"] or ops["fadd.2d"]):
            rows.append(dict(start=origin+start, end=origin+end, samples=hits, ops=ops,
                             share=hits/sum(counts.values())))
    return sorted(rows, key=lambda row: (-row["samples"], row["end"]-row["start"]))[:12]


stem, out_name = sys.argv[1:]
out = Path(out_name).resolve()
plan = read(Path(stem + "-matched/plan.json"))
repetitions = {"small": 4400, "stock": 1200, "large": 650}
findings = {}
for size, repeats in repetitions.items():
    case = "backprop/" + size
    fixture = expected(case)
    root = Path(stem + "-qualified", case, "original")
    published = plan["actors"]["entry"][case]["B"]
    source = Path(published["path"], published["binary"])
    assert digest(source) == published["binary_sha256"]
    control = plan["actors"]["entry"][case]["C"]
    pad = entry_address(source) % PAGE or PAGE
    ordered = worker(root, "A", "entry", pad, out / case / "ordered",
                     fixture, digest(root / "entry.o"))
    assert ordered["output_sha256"] == published["output_sha256"]
    where = out / case / "profile"
    root_code, fold_code = link(ordered, where)
    c_code, c_relocations = capture_c(control, Path(control["path"]), where)
    runs = {}
    for period in (173, 277):
        mech = profile(ordered, where, (root_code, fold_code), repeats, period)
        samples = (where / f"samples-{period}.txt").read_text()
        counts, names = raw_counts(samples)
        root_asm = where / "root.asm"
        if not root_asm.exists():
            root_asm = where / "mech-entry.asm"
        mech["hot_loops"] = top_loops(decode(root_asm.read_text()), counts)
        if fold_code:
            mech["hot_loops"] += top_loops(decode((where / "fold.asm").read_text()), counts, min(fold_code))
        mech["phase_samples"] = sum(names.values())
        inputs = control["arguments"][0]
        c_samples = run(["./c-profile", inputs, str(repeats), str(max(c_code) + 4), str(period)],
                        where, f"c-{period}")
        (where / f"c-{period}.samples").write_text(c_samples)
        [line] = [row for row in c_samples.splitlines() if row.startswith("{")]
        assert json.loads(line)["values"] == fixture["expected"]
        counts, names = raw_counts(c_samples)
        runs[str(period)] = dict(mech=mech, c=dict(samples=sum(names.values()), symbols=names,
                                                      hot_loops=top_loops(c_code, counts)))
        print(size, period, mech["phase_samples"], sum(names.values()),
              "Mech/C numerical samples", flush=True)
    findings[size] = dict(runs=runs, compiled_object=ordered["object_sha256"],
                         published_entry=entry_address(source), profiled_entry=ordered["entry_address"],
                         c_worker=control["binary_sha256"], c_address_changes=c_relocations)
    write(out / "results.json", findings)
