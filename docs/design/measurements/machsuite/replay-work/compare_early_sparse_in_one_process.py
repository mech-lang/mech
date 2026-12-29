"""Compare byte-verified CSR leaves on the same buffers within each process."""
from argparse import ArgumentParser
from collections import defaultdict
from pathlib import Path
from random import Random
from statistics import median
import re
import struct
import subprocess

from attribute_window import decode
from audit_shared_sparse_tails import OBJDUMP, disassemble, fixture, leaf
from recover_workers import CLANG, digest, read, write

cli = ArgumentParser(description=__doc__)
cli.add_argument("--parent", default="narrow-stencil-sums")
cli.add_argument("--first", default="interleaved-gather-guards")
cli.add_argument("--second", default="proved-sparse-row-availability")
cli.add_argument("--out", type=Path, default=Path("csr-shared-buffers"))
cli.add_argument("--regular", action="store_true")
args = cli.parse_args()
out = args.out.resolve()
out.mkdir()
stems = (args.parent, args.first, args.second)
split, repair = (read(Path(stem + "-proof/emitted.json")) for stem in stems[1:])
sizes = ("small", "stock", "large")
roles = "abr"
anchors = (0x2d30, 0x2db0)
assembly = [".text"]
symbols, kernels, cases = {}, {}, {}
rust_decls, functions, inputs = [], [], []

for size in sizes:
    case = f"spmv/{size}"
    regions, rows, terms = fixture(Path("cases", case, "typed-inputs.json"))
    if args.regular:
        name, address, _ = regions[-1]
        assert name == "offsets" and 2 * rows <= terms
        regions[-1] = name, address, list(range(0, 2 * rows + 1, 2))
    datasets = []
    for name, _, data in regions[1:]:
        file = f"{size}-{name}.bin"
        (out / file).write_bytes(struct.pack(f"<{len(data)}Q", *data))
        datasets.append(f'words(include_bytes!("{file}"))')
    inputs.append(f"        [{', '.join(datasets)}],")
    cases[size] = dict(rows=rows, terms=terms)
    functions.append("        [")
    for arm, stem, facts, wire in zip(roles, stems, (repair, split, repair), "ABB", strict=True):
        check = facts[case]
        path = Path(stem + "-qualified", case, "original", "entry.o")
        if not path.exists():
            path = Path(stem + "-probe-objects", case, "entry.o")
        obj = digest(path)
        assert obj == check["objects"][wire]
        listing = disassemble(path)
        start, words_by_pc = leaf(listing)
        assert words_by_pc == {int(pc): word for pc, word in check["leaf_words"][wire].items()}
        words = list(words_by_pc.values())
        assert list(words_by_pc) == list(range(0, 4*len(words), 4))
        relocations = subprocess.check_output([OBJDUMP, "-r", path], text=True)
        text_relocs = relocations.split("RELOCATION RECORDS FOR [__text]:")[1].split("RELOCATION RECORDS",1)[0]
        assert all(not start <= int(pc,16) < start+4*len(words)
                   for pc in re.findall(r"(?m)^([0-9a-f]+) ", text_relocs))
        # All reached address expressions are register-relative.
        for pc, (op, operands) in decode(listing).items():
            if pc not in words_by_pc:
                continue
            assert op not in ("bl", "blr", "adr", "adrp", "br")
            if op.startswith(("b.", "cb", "tb")) or op == "b":
                destination = int(operands.rsplit(", ", 1)[-1].split()[0], 16) - start
                assert destination in words_by_pc
        image = f"{size}-{arm}.bin"
        (out / image).write_bytes(struct.pack(f"<{len(words)}I", *(int(w,16) for w in words)))
        kernels[(size,arm)] = dict(object_sha256=obj, words=len(words), image=image)
        names = []
        for i, anchor in enumerate(anchors):
            pad = anchor - check["arithmetic"][wire]["first"]
            assert pad % 4 == 0 and 0 <= pad < 16384
            symbol = f"probe_{size}_{arm}_{i}"
            assembly += [".p2align 14", f".space {pad}", f".globl _{symbol}",
                         f"_{symbol}:", f'.incbin "{image}"']
            rust_decls.append(f"    fn {symbol}(out: *mut u64, w: *const u64, k: *const u64, v: *const u64, r: *const u64) -> u64;")
            names.append(symbol)
            symbols[symbol] = dict(pad=pad, size=size, role=arm, layout=i, words=words)
        functions.append(f"            [{', '.join(names)}],")
    functions.append("        ],")

rng = Random(9973441)
jobs = [(size, pad, variant) for size in range(len(sizes))
        for pad in range(len(anchors)) for variant in range(len(roles))]
orders = {job: [0,1]*24 for job in jobs}
for order in orders.values():
    rng.shuffle(order)
schedule = []
for block in range(48):
    entries = jobs.copy()
    rng.shuffle(entries)
    schedule += [(block, *job, orders[job][block]) for job in entries]
assert len(schedule) == 864

(out / "leaves.s").write_text("\n".join(assembly)+"\n")
code = r'''
use std::hint::black_box;
use std::time::Instant;

type Entry = unsafe extern "C" fn(*mut u64, *const u64, *const u64, *const u64, *const u64) -> u64;

unsafe extern "C" {
DECLARATIONS
}

fn words(bytes: &[u8]) -> Vec<u64> {
    bytes.chunks_exact(8).map(|word| u64::from_le_bytes(word.try_into().unwrap())).collect()
}

fn reference(data: &[Vec<u64>; 4]) -> Vec<u64> {
    let [weights, keys, values, offsets] = data;
    offsets.windows(2).map(|row| {
        (row[0] as usize..row[1] as usize).fold(0.0f64, |sum, index| {
            sum + f64::from_bits(weights[index]) * f64::from_bits(values[keys[index] as usize])
        }).to_bits()
    }).collect()
}

fn measure(run: Entry, data: &[Vec<u64>; 4], output: &mut [u64], count: usize) -> u128 {
    let [weights, keys, values, offsets] = data;
    let run = black_box(run);
    let cursor = output.as_mut_ptr();
    let mut status = 0u64;
    let start = Instant::now();
    for _ in 0..count {
        status |= unsafe { run(cursor, weights.as_ptr(), keys.as_ptr(), values.as_ptr(), offsets.as_ptr()) };
    }
    let elapsed = start.elapsed().as_nanos();
    assert_eq!(status, 0);
    elapsed
}

fn main() {
    let functions: [[[Entry;2];3];3] = [
FUNCTIONS
    ];
    let data: [[Vec<u64>;4];3] = [
INPUTS
    ];
    let expected = data.each_ref().map(reference);
    let mut outputs = expected.each_ref().map(|row| vec![u64::MAX; row.len()]);
    for (i, group) in functions.iter().enumerate() {
        for pair in group {
            for kernel in pair {
                measure(*kernel, &data[i], &mut outputs[i], 16);
                assert_eq!(outputs[i], expected[i]);
            }
        }
    }
    let schedule: &[(usize,usize,usize,usize,usize)] = &[
SCHEDULE
    ];
    for &(block, size, pad, variant, reverse) in schedule {
        let pair = [functions[size][0][pad], functions[size][variant][pad]];
        let mut times = [0u128; 2];
        for arm in [reverse, 1-reverse] {
            times[arm] = measure(pair[arm], &data[size], &mut outputs[size], 256);
            assert_eq!(outputs[size], expected[size]);
        }
        println!("{block} {size} {pad} {variant} {reverse} {} {}", times[0], times[1]);
    }
}
'''
for marker, pieces in (("DECLARATIONS",rust_decls), ("FUNCTIONS",functions), ("INPUTS",inputs),
                       ("SCHEDULE",[f"        {job}," for job in schedule])):
    code = code.replace(marker, "\n".join(pieces))
(out / "probe.rs").write_text(code)
subprocess.run([CLANG,"-arch","arm64","-c","leaves.s","-o","leaves.o"],cwd=out,check=True)
subprocess.run(["rustc","--edition=2024","-O","-C","link-arg=leaves.o","probe.rs","-o","probe"],
               cwd=out,check=True)
for name, fact in symbols.items():
    asm = subprocess.check_output([OBJDUMP,"-d","--disassemble-symbols=_"+name,out/"probe"],text=True)
    insns = re.findall(r"(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+",asm)
    assert [w for _,w in insns[:len(fact["words"])]] == fact["words"], name
    address = int(insns[0][0],16)
    assert address % 16384 == fact["pad"], (name,hex(address),fact["pad"])
    fact["address"] = hex(address)
write(out/"plan.json",dict(schedule=schedule,symbols=symbols,rows=cases,roles=dict(zip(roles,stems)),
                           loops_per_block=256,placed_first_comparisons=anchors,
                           two_terms_per_row=args.regular,
                           binary_sha256=digest(out/"probe")))

with (out/"observations.txt").open("x") as f:
    subprocess.run(["./probe"],cwd=out,stdout=f,check=True)
rows = [tuple(map(int,line.split())) for line in (out/"observations.txt").read_text().splitlines()]
assert [row[:5] for row in rows] == schedule
data=defaultdict(list)
for _,size,layout,var,_,a,b in rows:
    assert a>0 and b>0
    data[sizes[size],layout,roles[var]].append((a,b))
rng = Random(9973442)
draws = [rng.choices(range(48),k=48) for _ in range(10000)]
result = {}
for (size,layout,role), samples in sorted(data.items()):
    assert len(samples)==48
    def ratio(items):
        a,b = zip(*items)
        return median(a)/median(b)
    ratios = sorted(ratio(samples[i] for i in draw) for draw in draws)
    speed = ratio(samples)
    row = dict(speedup=speed, ci95=[ratios[250], ratios[9749]])
    result[f"{size}/{layout}/{role}"]=row
    print(size,layout,role,*(f"{(x-1)*100:+.2f}%" for x in (speed,*row["ci95"])),flush=True)
write(out/"results.json",dict(ratios=result,plan_sha256=digest(out/"plan.json"),
                              observations_sha256=digest(out/"observations.txt")))
