"""Compare the exact native stencil routines on identical buffers."""
from collections import defaultdict
from pathlib import Path
from random import Random
from statistics import median
import re
import struct
import subprocess
import sys

from attribute_window import decode
from audit_deinterleaved_halfword_packs import live_words
from verify_window_masks import disassemble,literals,machine_words
from storage_crossover_trace import Local
from audit_narrow_stencil_sums import HalfwordTrace, arithmetic
from audit_paired_stencil_edges import GEOMETRY, expected_result, inputs
from profile_radix_hot_paths import OBJDUMP
from recover_workers import CLANG, digest, read, write

stem, baseline, *flags = sys.argv[1:]
assert not flags
fallback = bool(flags)
root = Path(stem + ("-word-fallback-same-buffers" if fallback else "-storage-crossover")).resolve()
root.mkdir()
proof = read(Path(stem + "-proof/emitted.json"))
rng = Random(11463128)
layouts = (0x2D30, 0x2DB0)
assembly, declarations, entries, datasets = [".text"], [], [], []
images, symbols = {}, {}
sizes = ("stock", "large")
for size in sizes:
    case = "stencil3d/" + size
    fact = proof[case]
    grid, coefficients = inputs(case)
    if fallback:
        grid[len(grid) // 2] = 5462
    oracle, _ = expected_result(grid, coefficients, GEOMETRY[size])
    for name, data in (("grid", struct.pack(f"<{len(grid)}q", *grid)),
                       ("coeff", struct.pack(f"<{len(coefficients)}q", *coefficients)), ("output", oracle)):
        (root / f"{size}-{name}.bin").write_bytes(data)
    datasets.append(f'    (include_bytes!("{size}-grid.bin"), include_bytes!("{size}-coeff.bin"), include_bytes!("{size}-output.bin")),')
    roles = []
    for role, revision in zip("AB", (baseline, stem), strict=True):
        path = Path(revision + "-qualified", case, "original", "entry.o")
        assert digest(path) == fact["objects"][role]
        asm = disassemble(path, fact["symbol"])
        start, words = live_words(asm)
        assert words == {int(key): word for key, word in fact["leaf_words"][role].items()}
        w,h,z=GEOMETRY[size]
        scratch_offset=8*len(grid)-2*(len(grid)-2*w)
        assert scratch_offset in (98368,230496)
        # A has a fourth argument for the private packed base. Prove on the
        # exact literal bytes and input that it can use B's result tail.
        trace=Local(asm,grid,coefficients)
        if role=='A':trace.registers['x3']=trace.regions['output'][0]+scratch_offset
        dynamic=trace.run()
        assert dynamic['packed_read_bytes']==fact['counts'][role]['packed_read_bytes']
        assert min(trace.read_packed_locations)==scratch_offset
        assert trace.regions['output'][1]==oracle and len(trace.result_writes)==len(grid)
        assert literals(asm)==fact['mask_words'][role]
        stop=max(int(k)+16 for k in literals(asm))
        words={p:v for p,v in machine_words(asm)[1].items() if p<stop}
        assert tuple(words) == tuple(range(0, len(words) * 4, 4))
        relocs = subprocess.check_output([OBJDUMP, "-r", path], text=True)
        text = relocs.split("RELOCATION RECORDS FOR [__text]:")[1].split("RELOCATION RECORDS", 1)[0]
        assert all(not start <= int(pc, 16) < start + len(words)*4
                   for pc in re.findall(r"(?m)^([0-9a-f]+) ", text))
        for pc, (op, args) in decode(asm).items():
            if pc not in words:
                continue
            assert op not in ("bl", "blr", "br", "adr", "adrp")
            if op == "b" or op.startswith(("b.", "cb", "tb")):
                assert int(args.rsplit(", ", 1)[-1].split()[0], 16) - start in words
        loop = fact["arithmetic"][role]
        if fallback and size != "small":
            loop = arithmetic(asm, False)
            trace = HalfwordTrace(asm, grid, coefficients)
            trace.run()
            assert trace.visits[loop["first"]] and not trace.counts["add.8h"]
            assert trace.counts["mla.4s"] and trace.regions["output"][1] == oracle
        image = f"{size}-{role}.bin"
        (root / image).write_bytes(struct.pack(f"<{len(words)}I", *(int(word,16) for word in words.values())))
        images[image] = dict(object=fact["objects"][role], sha256=digest(root / image), words=list(words.values()))
        symbols_for_role = []
        for layout, anchor in enumerate(layouts):
            name = f"probe_{size}_{role.lower()}_{layout}"
            offset = anchor-loop["first"]
            assert 0 <= offset < 16384 and offset % 4 == 0
            assembly += [".p2align 14", f".space {offset}", f".globl _{name}", f"_{name}:", f'.incbin "{image}"']
            args = "out: *mut i64, grid: *const i64, coeff: *const i64"
            ty = "ResultBank" if role == "B" else "SeparateBank"
            if ty == "SeparateBank":
                args += ", scratch: *mut i64"
            declarations.append(f"    fn {name}({args}) -> u64;")
            symbols_for_role.append(f"Leaf::{ty}({name})")
            symbols[name] = dict(offset=offset, image=image, arithmetic_offset=anchor)
        roles.append("[" + ", ".join(symbols_for_role) + "]")
    entries.append("    [" + ", ".join(roles) + "],")

keys = [(size, layout, variant, mode)
        for size in range(2) for layout in range(2) for variant in range(3) for mode in range(2)]
orders = {key: [0, 1] * 24 for key in keys}
for order in orders.values():
    rng.shuffle(order)
schedule = [(block, *key, orders[key][block])
            for block in range(48) for key in rng.sample(keys, len(keys))]
code = r'''
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Copy)]
enum Leaf {
    ResultBank(unsafe extern "C" fn(*mut i64, *const i64, *const i64) -> u64),
    SeparateBank(unsafe extern "C" fn(*mut i64, *const i64, *const i64, *mut i64) -> u64),
}
unsafe extern "C" {
DECLARATIONS
}

const LEAVES: [[[Leaf; 2]; 2]; 2] = [
ENTRIES
];
const INPUTS: [(&[u8], &[u8], &[u8]); 2] = [
DATASETS
];
const SCHEDULE: &[(usize, usize, usize, usize, usize, usize)] = &[
SCHEDULE_ITEMS
];

fn words(bytes: &[u8]) -> Vec<i64> {
    bytes.chunks_exact(8).map(|word| i64::from_le_bytes(word.try_into().unwrap())).collect()
}

fn measure(leaf: Leaf, grid: &[i64], coeff: &[i64], dest: &mut [i64], scratch: &mut [i64], cold: bool, offset: Option<usize>) -> u128 {
    dest.fill(i64::MAX);
    let leaf = black_box(leaf);
    if cold {
        let cache = black_box(vec![0f64; 32770 * 1024 / 8]);
        let mut sum = 0.0;
        for value in black_box(&cache) {
            sum += *value;
        }
        black_box(sum);
    }
    let count = if cold { 1 } else { 128 };
    let mut status = 0;
    let dest_ptr = dest.as_mut_ptr();
    let scratch_ptr = if let Some(bytes)=offset {
        assert!(bytes%8==0 && bytes<dest.len()*8);
        unsafe { dest_ptr.add(bytes/8) }
    } else { scratch.as_mut_ptr() };
    let start = Instant::now();
    match leaf {
        Leaf::ResultBank(run) => for _ in 0..count {
            status |= unsafe { run(dest.as_mut_ptr(), grid.as_ptr(), coeff.as_ptr()) };
        },
        Leaf::SeparateBank(run) => for _ in 0..count {
            status |= unsafe { run(dest_ptr, grid.as_ptr(), coeff.as_ptr(), scratch_ptr) };
        },
    };
    let elapsed = start.elapsed().as_nanos();
    assert_eq!(status, 0);
    elapsed
}

fn main() {
    let data = INPUTS.map(|(grid, coeff, expect)| (words(grid), words(coeff), words(expect)));
    let mut dest = data.each_ref().map(|(_,_,expected)| vec![0; expected.len()]);
    let mut scratch = data.each_ref().map(|(grid,_,_)| vec![0; grid.len()]);
    for &(block, size, layout, variant, mode, reverse) in SCHEDULE {
        let (grid, coeff, expected) = &data[size];
        let roles = [0, usize::from(variant == 1)];
        let mut times = [0; 2];
        for arm in [reverse, 1 - reverse] {
            times[arm] = measure(LEAVES[size][roles[arm]][layout], grid, coeff, &mut dest[size], &mut scratch[size], mode == 1, (arm==1 && variant==2).then_some([98368,230496][size]));
            assert_eq!(&dest[size], expected);
        }
        println!("{block} {size} {layout} {variant} {mode} {reverse} {} {}", times[0], times[1]);
    }
}
'''
for key, values in (("DECLARATIONS", declarations), ("ENTRIES", entries), ("DATASETS", datasets),
                    ("SCHEDULE_ITEMS", [f"    {job}," for job in schedule])):
    code = code.replace(key, "\n".join(values))
(root / "leaves.s").write_text("\n".join(assembly) + "\n")
(root / "probe.rs").write_text(code)
subprocess.run([CLANG, "-arch", "arm64", "-c", "leaves.s", "-o", "leaves.o"], cwd=root, check=True)
subprocess.run(["rustc", "--edition=2024", "-O", "-C", "link-arg=leaves.o", "probe.rs", "-o", "probe"],
               cwd=root, check=True)
for name, fact in symbols.items():
    asm = disassemble(root / "probe", "_" + name)
    pc, words = machine_words(asm)
    assert (pc % 16384) == fact["offset"]
    assert list(words.values())[:len(images[fact["image"]]["words"])] == images[fact["image"]]["words"]
    fact["address"] = hex(pc)
plan = root / "plan.json"
write(plan, dict(schedule=schedule, layouts=layouts, images=images, symbols=symbols,
                 executable=digest(root/"probe"), word_fallback=fallback, cold_walk_bytes=32770*1024, warm_repetitions=128))
observations = root / "observations.txt"
with observations.open("x") as log:
    subprocess.run(["./probe"], cwd=root, stdout=log, check=True)
rows = [tuple(map(int, line.split())) for line in observations.read_text().splitlines()]
assert [r[:6] for r in rows] == schedule
by_case = defaultdict(list)
for _,size,layout,variant,mode,_,a,b in rows:
    assert a > 0 and b > 0
    by_case[size,layout,variant,mode].append((a,b))
draws = [rng.choices(range(48), k=48) for _ in range(10000)]
result = {}
for (size,layout,variant,mode), pairs in sorted(by_case.items()):
    assert len(pairs) == 48
    a,b = zip(*pairs)
    speeds = sorted(median(a[i] for i in draw)/median(b[i] for i in draw) for draw in draws)
    speedup = median(a)/median(b)
    name = f"{sizes[size]}/{layouts[layout]:x}/{['AA','AB','same-code-new-base'][variant]}/{'cold' if mode else 'warm'}"
    result[name] = dict(ratio=speedup, ci95=[speeds[250], speeds[9749]])
    print(name, *(f"{(v-1)*100:+.2f}%" for v in [speedup, speeds[250], speeds[9749]]), flush=True)
write(root/"results.json", dict(cases=result, plan_sha256=digest(plan), observations_sha256=digest(observations)))
