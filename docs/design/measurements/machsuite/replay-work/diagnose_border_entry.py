"""Attribute an official-boundary entry to its byte-verified numerical leaf."""
from collections import defaultdict
from pathlib import Path
from random import Random
from shutil import copyfile, copytree
from statistics import median
from struct import pack, pack_into, unpack_from
import json
import subprocess
import sys

from audit_deinterleaved_halfword_packs import disassemble, live_words
from check_sparse_placement import worker
from recover_workers import digest, expected, outputs, read, write

stem, baseline = sys.argv[1:]
case = "stencil3d/small"
out = Path(stem + "-entry-stages").resolve()
out.mkdir()
proof = read(Path(stem + "-proof/emitted.json"))[case]
frozen = read(Path(stem + "-placement-stencil3d-small/plan.json"))
fixture = expected(case)


def redirect_leaf(old, new):
    # The original machine words stay in place. Retarget the single root
    # call relocation to the diagnostic wrapper and expose its original callee.
    original = old.read_bytes()
    buf = bytearray(original)

    def get(at):
        return unpack_from("<I", buf, at)[0]

    def put(at, value):
        pack_into("<I", buf, at, value)

    assert (get(0), get(4), get(12)) == (0xFEEDFACF, 0x100000C, 1)
    commands, at = {}, 32
    for _ in range(get(16)):
        commands[get(at)] = at
        at += get(at + 4)
    assert set(commands) == {0x19, 2, 11}
    seg, table, dy = (commands[k] for k in (0x19, 2, 11))
    assert get(seg + 64) == 1
    sect = seg + 72
    text, count, rels, nrel = (get(sect + i) for i in (48, 40, 56, 60))
    off, n, strings, size = (get(table + i) for i in (8, 12, 16, 20))
    il, nl, ig, ng, iu, nu = (get(dy + i) for i in (8, 12, 16, 20, 24, 28))
    assert il == 0 and nl == ig and nl + ng == iu and iu + nu == n
    assert off + n * 16 == strings and strings + size == len(buf) and rels + nrel * 8 == off
    symbols = [bytes(buf[off + 16 * i:off + 16 * (i + 1)]) for i in range(n)]
    names = [bytes(buf[strings + get(off + 16 * i):]).split(b"\0", 1)[0] for i in range(n)]
    target = names.index(proof["symbol"].encode())
    assert target < nl and symbols[target][4] == 0xE
    order = [i for i in range(nl) if i != target] + [target] + list(range(nl, n))
    records = [bytearray(symbols[i]) for i in order]
    records[nl - 1][4] = 0xF
    records.append(pack("<IBBHQ", size, 1, 0, 0, 0))
    extra = b"_observe_stencil_leaf\0"
    extra += b"\0" * (-len(extra) % 8)
    relocations = []
    for i in range(nrel):
        position = rels + i * 8
        field = get(position + 4)
        if field & (1 << 27) == 0:
            continue
        index = field & 0xFFFFFF
        if index == target:
            assert field >> 28 == 2
            relocations.append(get(position))
            index = n
        else:
            index = order.index(index)
        put(position + 4, (field & 0xFF000000) | index)
    assert len(relocations) == 1
    for key, value in ((table+12,n+1), (table+16,strings+16), (table+20,size+len(extra)),
                       (dy+12,nl-1), (dy+16,nl-1), (dy+20,ng+1), (dy+28,nu+1)):
        put(key, value)
    buf[off:strings] = b"".join(records)
    buf.extend(extra)
    assert bytes(buf[text:text + count]) == original[text:text + count]
    new.write_bytes(buf)
    return relocations[0]


hook = r'''
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

static LEAF_NS: AtomicU64 = AtomicU64::new(0);
static LEAF_CALLS: AtomicU64 = AtomicU64::new(0);
static OUT_ADDRESS: AtomicU64 = AtomicU64::new(0);
static GRID_ADDRESS: AtomicU64 = AtomicU64::new(0);

unsafe extern "C" {
    #[link_name = ".Lfn6"]
    fn numeric_leaf(output: *mut i64, grid: *const i64, coefficients: *const i64) -> u64;
}

#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn observe_stencil_leaf(
    output: *mut i64,
    grid: *const i64,
    coefficients: *const i64,
) -> u64 {
    let start = Instant::now();
    let status = unsafe { numeric_leaf(output, grid, coefficients) };
    let elapsed = start.elapsed().as_nanos() as u64;
    LEAF_NS.store(elapsed, Relaxed);
    LEAF_CALLS.fetch_add(1, Relaxed);
    OUT_ADDRESS.store(output as u64, Relaxed);
    GRID_ADDRESS.store(grid as u64, Relaxed);
    status
}
'''

sources, changes = {}, {}
for role, revision in zip("AB", (baseline, stem), strict=True):
    source = Path(revision + "-qualified", case, "original")
    assert digest(source / "entry.o") == proof["objects"][role]
    path = out / ("source-" + role)
    path.mkdir()
    changes[role] = redirect_leaf(source / "entry.o", path / "entry.o")
    for name in ("packets.rs", "entry-link.json"):
        copyfile(source / name, path / name)
    copytree(source / "compact_runtime", path / "compact_runtime")
    code = (source / "entry.rs").read_text()
    header = '    let start = timed.then(Instant::now);'
    body = '        println!("sample {:.17e}", duration.as_secs_f64());'
    assert code.count(header) == code.count(body) == 1
    code = code.replace(header, "    LEAF_CALLS.store(0, Relaxed);\n" + header)
    code = code.replace(body, body + r'''
        assert_eq!(LEAF_CALLS.load(Relaxed), 1);
        println!("leaf {} {} {}", LEAF_NS.load(Relaxed), OUT_ADDRESS.load(Relaxed), GRID_ADDRESS.load(Relaxed));''')
    (path / "entry.rs").write_text(code + hook)
    sources[role] = path

actors, addresses = {}, {}
for offset in ("2e00", "2e80"):
    actors[offset], addresses[offset] = {}, {}
    for role, path in sources.items():
        linked = worker(path, role, "entry", int(offset, 16), out, fixture, digest(path / "entry.o"))
        original = frozen["actors"]["entry/" + offset][role]
        assert linked["entry_address"] == original["entry_address"]
        assert linked["output_sha256"] == original["output_sha256"]
        before = Path(original["path"], original["binary"])
        after = Path(linked["path"], linked["binary"])
        leaf_addr, words = live_words(disassemble(after, proof["symbol"]))
        previous_addr, previous_words = live_words(disassemble(before, proof["symbol"]))
        from verify_window_masks import disassemble as read_literals, literals
        assert literals(read_literals(after,proof["symbol"]))==literals(read_literals(before,proof["symbol"]))==proof["mask_words"][role]
        assert words == previous_words == {int(k): v for k, v in proof["leaf_words"][role].items()}
        root_addr, root = live_words(disassemble(after, "_mech_compact_closed_v2"))
        old_root_addr, old_root = live_words(disassemble(before, "_mech_compact_closed_v2"))
        obj_addr, obj = live_words(disassemble(path / "entry.o", "_mech_compact_closed_v2"))
        changed = changes[role] - obj_addr
        assert root_addr == old_root_addr and len(root) == len(old_root) == len(obj)
        assert all(root[pos] == obj[pos] or old_root[pos] != obj[pos] for pos in root)
        opcode = int(root[changed], 16)
        assert opcode >> 26 == 0b100101
        [target] = [int(row.split()[0], 16) for row in subprocess.check_output(
            ["nm", "-n", str(after)], text=True).splitlines() if row.endswith(" _observe_stencil_leaf")]
        imm = (opcode & ((1 << 26) - 1)) << 2
        if imm >= 1 << 27:
            imm -= 1 << 28
        assert target == root_addr + changed + imm
        actors[offset][role] = linked
        addresses[offset][role] = dict(root=hex(root_addr), leaf=hex(leaf_addr), official_leaf=hex(previous_addr),
                                       hot=hex(leaf_addr+proof["arithmetic"][role]["first"]), wrapper=hex(target))
    assert addresses[offset]["A"]["leaf"] == addresses[offset]["B"]["leaf"]
    print(offset, addresses[offset], flush=True)

rng = Random(1127301)
jobs = [(offset, variant) for offset in actors for variant in ("AA", "AB")]
orders = {key: [False, True] * 24 for key in jobs}
for order in orders.values():
    rng.shuffle(order)
schedule = [[list(key) + [orders[key][block]] for key in rng.sample(jobs, len(jobs))] for block in range(48)]
plan = out / "plan.json"
write(plan, dict(actors=actors, schedule=schedule, addresses=addresses, relocation=changes))


def sample(actor):
    run = subprocess.run(["./" + actor["binary"], "sample"], cwd=actor["path"],
                         capture_output=True, text=True, check=True, timeout=180)
    lines = run.stdout.splitlines()
    [diagnostic] = [line for line in lines if line.startswith("leaf ")]
    word_hash, full = outputs([line for line in lines if line != diagnostic], fixture, timed=True)
    assert word_hash == actor["output_sha256"]
    leaf, out_address, grid_address = (int(x) for x in diagnostic.split()[1:])
    assert 0 < leaf <= full
    return dict(entry=full, leaf=leaf, outside=full-leaf,
                output_offset=out_address % 16384, grid_offset=grid_address % 16384)


observations, rows = out / "observations.jsonl", defaultdict(list)
with observations.open("x") as log:
    for block, steps in enumerate(schedule):
        for offset, variant, reverse in steps:
            roles = tuple(reversed(variant)) if reverse else tuple(variant)
            values = [sample(actors[offset][role]) for role in roles]
            pair = values[::-1] if reverse else values
            rows[offset,variant].append(pair)
            print(json.dumps(dict(block=block, offset=offset, variant=variant, reverse=reverse, pair=pair)),
                  file=log, flush=True)

draws = [rng.choices(range(48), k=48) for _ in range(10_000)]
summary = {}
for (offset, variant), records in rows.items():
    assert len(records) == 48
    key = offset + "/" + variant
    summary[key] = {}
    for name in ("entry", "leaf", "outside"):
        before, after = ([pair[role][name] for pair in records] for role in (0, 1))
        assert min(before + after) > 0
        speedup = median(before)/median(after)
        values = sorted(median(before[i] for i in draw)/median(after[i] for i in draw) for draw in draws)
        summary[key][name] = dict(ratio=speedup, ci95=[values[250], values[9749]])
        print(key, name, *(f"{(v - 1) * 100:+.2f}%" for v in (speedup, values[250], values[9749])), flush=True)
write(out / "results.json", dict(cases=summary, plan_sha256=digest(plan),
                                 observation_sha256=digest(observations)))
