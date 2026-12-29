"""Compare exact short-window leaves and their admission prefixes on shared buffers."""
from argparse import ArgumentParser
from collections import defaultdict
from pathlib import Path
from random import Random
from statistics import median
import re
import struct
import subprocess

from attribute_window import decode
from audit_deinterleaved_halfword_packs import disassemble, live_words
from audit_paired_stencil_edges import GEOMETRY, expected_result, inputs
from profile_radix_hot_paths import OBJDUMP
from recover_workers import CLANG, digest, read, write

cli = ArgumentParser(description=__doc__)
cli.add_argument("stem")
cli.add_argument("previous")
cli.add_argument("--cold", action="store_true")
args = cli.parse_args()
stem, previous = args.stem, args.previous
case = "stencil3d/small"
out = Path(stem + ("-evicted-leaf-stages" if args.cold else "-leaf-stages")).resolve()
out.mkdir()
proof = read(Path(stem + "-proof/emitted.json"))[case]
grid, coefficients = inputs(case)
expected, _ = expected_result(grid, coefficients, GEOMETRY["small"])
cut = {"A": 0x1AC, "B": 0x2CC}
scratch_offset = {"A": 0x2040, "B": 0x3020}
anchors = (0x2D30, 0x2DB0)
stages = ("full", "admission")
images, symbols, modifications = {}, {}, {}
assembly, declarations, functions, checks = [".text"], [], [], []

for name, items in (("grid", grid), ("coefficients", coefficients)):
    (out / (name + ".bin")).write_bytes(struct.pack(f"<{len(items)}q", *items))
(out / "expected.bin").write_bytes(expected)

for stage in stages:
    functions.append("        [")
    for role, revision in zip("AB", (previous, stem), strict=True):
        obj = Path(revision + "-qualified", case, "original", "entry.o")
        assert digest(obj) == proof["objects"][role]
        listing = disassemble(obj, proof["symbol"])
        start, words = live_words(listing)
        assert words == {int(pc): word for pc, word in proof["leaf_words"][role].items()}
        assert list(words) == list(range(0, len(words) * 4, 4))
        relocs = subprocess.check_output([OBJDUMP, "-r", obj], text=True)
        text = relocs.split("RELOCATION RECORDS FOR [__text]:")[1].split("RELOCATION RECORDS", 1)[0]
        assert all(not start <= int(pc,16) < start+len(words)*4 for pc in re.findall(r"(?m)^([0-9a-f]+) ", text))
        instructions = decode(listing)
        for pc, (op, operands) in instructions.items():
            if pc not in words:
                continue
            assert op not in ("bl", "blr", "adr", "adrp", "br")
            if op == "b" or op.startswith(("b.", "cb", "tb")):
                target = int(operands.rsplit(", ", 1)[-1].split()[0], 16) - start
                assert target in words
                assert stage == "full" or target not in (cut[role] + 4, cut[role] + 8)

        if stage == "admission":
            # The ready path has passed its last conditional branch and
            # has only used the prologue's one 16-byte stack record.
            point = cut[role]
            assert instructions[point - 4][0] == "cbnz" and instructions[point][0] == "ldr"
            assert words[0] == "d503237f" and words[4] == "a9bf7bfd"
            assert "a8c17bfd" in words.values() and "d65f0fff" in words.values()
            before = dict(words)
            for offset, word in enumerate(("d2800000", "a8c17bfd", "d65f0fff")):
                words[point + offset * 4] = word
            modifications[role] = {hex(pc): [before[pc], word] for pc, word in words.items() if before[pc] != word}
            lane = 4 if role == "A" else 2
            count = proof["counts"][role]["scans"] // 8
            padded = list(grid[9:9 + count]) + ([0, 0] if role == "B" else [])
            shape = f"<{len(padded)}{'i' if lane == 4 else 'h'}"
            expected_pack = struct.pack(shape, *padded)
            assert len(expected_pack) == proof["counts"][role]["packed_write_bytes"]
            file = f"pack-{role}.bin"
            (out / file).write_bytes(expected_pack)
            checks.append(f'    ({scratch_offset[role]}, include_bytes!("{file}")),')
        image = f"{stage}-{role}.bin"
        (out / image).write_bytes(struct.pack(f"<{len(words)}I", *(int(word, 16) for word in words.values())))
        images[image] = dict(sha256=digest(out / image), words=list(words.values()))
        head = proof["arithmetic"][role]["first"] if stage == "full" else proof["baseline" if role == "A" else "candidate"]["first"]
        names = []
        for layout, anchor in enumerate(anchors):
            name = f"probe_{stage}_{role.lower()}_{layout}"
            pad = anchor - head
            assert pad % 4 == 0 and 0 <= pad < 16384
            assembly += [".p2align 14", f".space {pad}", f".globl _{name}", f"_{name}:", f'.incbin "{image}"']
            declarations.append(f"    fn {name}(out: *mut i64, grid: *const i64, coefficients: *const i64) -> u64;")
            symbols[name] = dict(pad=pad, anchor=head, image=image)
            names.append(name)
        functions.append(f"            [{', '.join(names)}],")
    functions.append("        ],")

rng = Random(12467015)
jobs = [(stage, layout, variant) for stage in range(2) for layout in range(2) for variant in range(2)]
orders = {job: [0, 1] * 24 for job in jobs}
for order in orders.values():
    rng.shuffle(order)
schedule = []
for block in range(48):
    jobs_now = jobs.copy()
    rng.shuffle(jobs_now)
    schedule.extend((block, *job, orders[job][block]) for job in jobs_now)

code = r'''
use std::hint::black_box;
use std::time::Instant;

type Entry = unsafe extern "C" fn(*mut i64, *const i64, *const i64) -> u64;

unsafe extern "C" {
DECLARATIONS
}

const PACKING: [(usize, &[u8]); 2] = [
CHECKS
];

fn words(bytes: &[u8]) -> Vec<i64> {
    bytes.chunks_exact(8).map(|word| i64::from_le_bytes(word.try_into().unwrap())).collect()
}

fn measure(entry: Entry, grid: &[i64], coeff: &[i64], output: &mut [i64]) -> u128 {
    output.fill(i64::MAX);
    let entry = black_box(entry);
    let mut status = 0;
    if EVICT {
        let cache = black_box(vec![0f64; 32770 * 1024 / 8]);
        let mut sum = 0.0;
        for value in black_box(&cache) {
            sum += *value;
        }
        black_box(sum);
    }
    let start = Instant::now();
    for _ in 0..CALLS {
        status |= unsafe { entry(output.as_mut_ptr(), grid.as_ptr(), coeff.as_ptr()) };
    }
    let elapsed = start.elapsed().as_nanos();
    assert_eq!(status, 0);
    elapsed
}

fn verify(stage: usize, arm: usize, output: &[i64], expected: &[i64]) {
    if stage == 0 {
        assert_eq!(output, expected);
    } else {
        let (offset, pack) = PACKING[arm];
        let bytes = unsafe { std::slice::from_raw_parts(output.as_ptr().cast::<u8>(), output.len() * 8) };
        assert_eq!(&bytes[offset..offset + pack.len()], pack);
        let initial = i64::MAX.to_le_bytes();
        for i in (0..offset).chain(offset + pack.len()..bytes.len()) {
            assert_eq!(bytes[i], initial[i % 8]);
        }
    }
}

fn main() {
    let entries: [[[Entry; 2]; 2]; 2] = [
FUNCTIONS
    ];
    let grid = words(include_bytes!("grid.bin"));
    let coeff = words(include_bytes!("coefficients.bin"));
    let expected = words(include_bytes!("expected.bin"));
    let mut output = vec![i64::MAX; expected.len()];
    for (stage, roles) in entries.iter().enumerate() {
        for (arm, positions) in roles.iter().enumerate() {
            for &entry in positions {
                measure(entry, &grid, &coeff, &mut output);
                verify(stage, arm, &output, &expected);
            }
        }
    }
    let schedule: &[(usize, usize, usize, usize, usize)] = &[
SCHEDULE
    ];
    for &(block, stage, layout, variant, reverse) in schedule {
        let mut times = [0; 2];
        let roles = [0, variant];
        for arm in [reverse, 1 - reverse] {
            let role = roles[arm];
            times[arm] = measure(entries[stage][role][layout], &grid, &coeff, &mut output);
            verify(stage, role, &output, &expected);
        }
        println!("{block} {stage} {layout} {variant} {reverse} {} {}", times[0], times[1]);
    }
}
'''
code = code.replace("EVICT", str(args.cold).lower()).replace("CALLS", "1" if args.cold else "512")
for key, pieces in (("DECLARATIONS", declarations), ("FUNCTIONS", functions), ("CHECKS", checks),
                    ("SCHEDULE", [f"        {job}," for job in schedule])):
    code = code.replace(key, "\n".join(pieces))
(out / "leaves.s").write_text("\n".join(assembly) + "\n")
(out / "probe.rs").write_text(code)
subprocess.run([CLANG, "-arch", "arm64", "-c", "leaves.s", "-o", "leaves.o"], cwd=out, check=True)
subprocess.run(["rustc", "--edition=2024", "-O", "-C", "link-arg=leaves.o", "probe.rs", "-o", "probe"],
               cwd=out, check=True)
for name, fact in symbols.items():
    listing = disassemble(out / "probe", "_" + name)
    raw = re.findall(r"(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+", listing)
    words = images[fact["image"]]["words"]
    assert [word for _, word in raw[:len(words)]] == words, name
    address = int(raw[0][0], 16)
    assert address % 16384 == fact["pad"]
    fact["address"] = hex(address)

plan = out / "plan.json"
write(plan, dict(
    blocks=48, schedule=schedule, stages=stages, calls_per_arm=1 if args.cold else 512,
    cache_walk_bytes=32770 * 1024 if args.cold else 0, modified_words=modifications,
    placed_loops=anchors, symbols=symbols, images=images, original_objects=proof["objects"],
    executable_sha256=digest(out / "probe"),
    original_grid_sha256=digest(out / "grid.bin"), oracle_sha256=digest(out / "expected.bin"),
))
obs = out / "observations.txt"
with obs.open("x") as log:
    subprocess.run(["./probe"], cwd=out, stdout=log, check=True)
readings = [tuple(map(int, row.split())) for row in obs.read_text().splitlines()]
assert [row[:5] for row in readings] == schedule
data = defaultdict(list)
for _, stage, layout, variant, _, a, b in readings:
    assert a > 0 and b > 0
    data[stage, layout, variant].append((a, b))
rng = Random(12467016)
draws = [rng.choices(range(48), k=48) for _ in range(10_000)]

def ratio(samples):
    before, after = zip(*samples)
    return median(before) / median(after)

report = {}
for (stage, layout, variant), samples in sorted(data.items()):
    assert len(samples) == 48
    values = sorted(ratio([samples[i] for i in draw]) for draw in draws)
    result = dict(ratio=ratio(samples), ci95=[values[250], values[9749]])
    name = f"{stages[stage]}/{anchors[layout]:x}/{'AB' if variant else 'AA'}"
    report[name] = result
    print(name, *(f"{(v - 1) * 100:+.2f}%" for v in (result["ratio"], *result["ci95"])), flush=True)
write(out / "results.json", dict(ratios=report, plan_sha256=digest(plan), observations_sha256=digest(obs)))
