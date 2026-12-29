"""Verify the fixed-row paths, gathered work and linked instructions."""
from argparse import ArgumentParser
from collections import Counter, defaultdict
from pathlib import Path
from struct import pack
from math import isfinite
from statistics import median
import json
import re
import subprocess

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

parser = ArgumentParser(description=__doc__)
parser.add_argument("stem")
parser.add_argument("parent")
parser.add_argument("--timed", action="store_true")
parser.add_argument("--prefetch", action="store_true")
parser.add_argument("--short", choices=("vector", "integer"))
args = parser.parse_args()
stem, parent = args.stem, args.parent
proof = Path(stem + "-proof")
changes = read(Path(stem + "-probe-objects/results.json"))
cases = {case for case, entry in changes.items() if entry["changed"]}
assert len(changes) == 30 and cases == {f"ellpack/{size}" for size in ("small", "stock", "large")}

def listing(path):
    return subprocess.check_output(
        [OBJDUMP, "-d", "--disassemble-symbols=_.Lfn6", path], text=True)

def words(text):
    rows = re.findall(r"(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+", text)
    assert rows
    return int(rows[0][0], 16), [word for _, word in rows]

def target(operands):
    return int(operands.split("<", 1)[0].strip().rsplit(" ", 1)[-1], 16)

def verify_ratios(observations, estimates):
    a, b, c = (median(row[arm] for row in observations) for arm in "ABC")
    assert len(observations) == 48
    assert [estimates[key]["ratio"] for key in ("baseline", "candidate", "speedup")] == [a/c, b/c, a/b]

def trace(asm, head, back, last, ordered, raw_tail=None, skip_hint_at=None):
    reached = []
    pc = head
    while head <= pc <= back:
        assert pc not in reached
        reached.append(pc)
        op, operands = asm[pc]
        if pc == back:
            assert op == "b" and target(operands) == head and not last
            break
        match op:
            case "b":
                take = True
            case "b.eq":
                take = last
            case "b.hs":
                take = pc == skip_hint_at
            case "b.vc":
                take = ordered
            case "cbnz":
                assert raw_tail is not None
                take = raw_tail
            case _:
                assert not op.startswith("b.") and op not in ("cbz", "tbnz", "tbz"), (pc, op)
                take = False
        pc = target(operands) if take else pc + 4
    return reached

def dense(case, asm, plan):
    width, rows = plan["fixed_width"], plan["rows"]
    fixture = read(Path("cases", case, "typed-inputs.json"))
    weights, keys, values = (fixture[name]["values"] for name in ("weights", "columns", "vector"))
    assert len(keys) == len(weights) == width * rows
    assert all(0 <= key < len(values) for key in keys)
    assert all(map(isfinite, weights + values))
    for row in range(rows):
        carry = 0.
        for at in range(row * width, (row + 1) * width):
            carry += weights[at] * values[keys[at]]
        assert isfinite(carry)
    [(head, back)] = [(lo, hi) for lo, hi, ops in loops(asm) if ops["fadd.2d"] == width
                      and any(op == "str" and operands.startswith("q")
                              for addr, (op, operands) in asm.items() if lo <= addr < hi)]
    hint_sites = [pc for pc in range(head, back, 4) if asm[pc][0] == "prfm"]
    if args.prefetch:
        assert len(hint_sites) == 4
        hint_gate = hint_sites[0] - 4
        assert asm[hint_gate][0] == "b.hs"
        cutoff = (rows - (512 + width * 8 - 1) // (width * 8)) & ~1
    else:
        assert not hint_sites
        hint_gate = None
        cutoff = 0
    reached = []
    for pair in range(rows // 2):
        skip_hint_at = hint_gate if 2 * pair >= cutoff else None
        ordered = trace(asm, head, back, pair + 1 == rows // 2, True, skip_hint_at=skip_hint_at)
        assert not any(op in ("cbnz", "umaxp.4s", "mov.d")
                       for op, _ in (asm[i] for i in ordered))
        reached += ordered
    expected_gathers = (rows // 2) * 2 * width
    if rows % 2:
        [(lo, hi)] = [(lo, hi) for lo, hi, ops in loops(asm) if lo > back and ops["fadd"]]
        offset = (rows - 1) * width + 4
        raw_tail = any(keys[i] or pack("<d", weights[i]) != bytes(8) for i in range(offset, rows * width))
        reached += trace(asm, lo, hi, True, not raw_tail, raw_tail)
        expected_gathers += width if raw_tail else 4
    ops = Counter(asm[pc][0] for pc in reached)
    assert ops["prfm"] == 2 * cutoff
    gathers = sum(op == "ldr" and bool(re.search(r"\[x3, x\d+, lsl #3\]", operands))
                  for op, operands in (asm[i] for i in reached))
    stores = [operands for op, operands in (asm[i] for i in reached) if op == "str"]
    assert gathers == expected_gathers == 2 * ops["fmul.2d"]
    assert len(stores) == (rows + 1) // 2 and sum(1 + x.startswith("q") for x in stores) == rows
    assert not any(op.startswith(("fmadd", "fmla", "fms")) for op in ops)
    assert not any("[sp" in asm[i][1] for i in reached)
    return dict(head=head, instructions=len(reached), gathers=gathers, stores=len(stores),
                ordered_additions=ops["fadd"] + 2 * ops["fadd.2d"],
                stack_operands=0, opcodes=dict(ops))

def short(case, asm, plan):
    width, rows = plan["fixed_width"], plan["rows"]
    fixture = read(Path("cases", case, "typed-inputs.json"))
    weights, keys, values = (fixture[name]["values"] for name in ("weights", "columns", "vector"))
    assert len(keys) == len(weights) == width * rows
    assert all(0 <= key < len(values) for key in keys)
    assert all(map(isfinite, weights + values))
    extents = []
    for row in range(rows):
        live = 0
        total = 0.
        for i in range(width):
            at = row * width + i
            if keys[at] or pack("<d", weights[at]) != bytes(8):
                live = i + 1
            total += weights[at] * values[keys[at]]
        assert isfinite(total)
        extents.append(max(2, (live + 1) // 2 * 2))
    [(head, back)] = [(lo, hi) for lo, hi, ops in loops(asm) if ops["prfm"] == 2]
    hint, = [pc - 4 for pc in range(head + 4, back, 4)
             if asm[pc][0] == "prfm" and asm[pc - 4][0] == "b.hs"]
    check, = [pc for pc in range(head, back, 4) if asm[pc][0] == "b.vs"]
    gates = {pc: terms for pc, terms in zip(
        [pc for pc in range(head, check, 4) if asm[pc][0] in ("cbz", "cbnz")],
        range(2, width, 2), strict=True)}
    if args.short == "vector":
        assert all(asm[pc - 8][0] == "umaxp.4s" and asm[pc - 4][0] == "mov.d" for pc in gates)
    if asm[back][0] == "b.ne":
        assert target(asm[back][1]) == head
        latch = back
    else:
        assert asm[back][0] == "b"
        latch, = [pc for pc in range(check, back, 4) if asm[pc][0] == "b.eq"]
    limit = rows - (512 + width * 8 - 1) // (width * 8)
    reached = []
    traffic = 0
    for row, extent in enumerate(extents):
        pc = head
        block = []
        while head <= pc <= back:
            assert pc not in block
            block.append(pc)
            op, operands = asm[pc]
            if pc == back:
                assert target(operands) == head and (op == "b.ne" or row + 1 < rows)
                break
            if pc == latch:
                take = row + 1 == rows
            elif pc == hint:
                take = row >= limit
            elif pc in gates:
                take = (op == "cbnz") == (extent > gates[pc])
            elif op in ("b.hs", "b.vs"):
                take = False
            else:
                assert not op.startswith("b.") and op not in ("cbz", "cbnz", "tbnz", "tbz"), (pc, op)
                take = op == "b"
            pc = target(operands) if take else pc + 4
        direct = [(op, operands) for op, operands in (asm[i] for i in block)
                  if op in ("ldr", "ldp") and re.search(r"\[x[12](?:, #0x[0-9a-f]+)?\]", operands)]
        count = sum((1 if op == "ldr" else 2) * (16 if operands.startswith("q") else 8)
                    for op, operands in direct)
        assert count == 16 * width, (case, row, count, direct)
        gathers = sum(op == "ldr" and bool(re.search(r"\[x3, x\d+, lsl #3\]", operands))
                      for op, operands in (asm[i] for i in block))
        assert gathers == extent, (case, row, gathers, extent)
        traffic += count
        reached += block
    ops = Counter(asm[pc][0] for pc in reached)
    assert ops["prfm"] == 2 * limit and ops["str"] == rows
    assert 2 * ops["fmul.2d"] + ops["fmul"] == sum(extents)
    assert ops["fadd"] == sum(extents) + sum(x != width for x in extents)
    assert not any(op.startswith(("fmadd", "fmla", "fms")) for op in ops)
    assert not any("[sp" in asm[pc][1] for pc in reached)
    return dict(head=head, instructions=len(reached), gathers=sum(extents), stores=ops["str"],
                ordered_additions=ops["fadd"], useful_terms=dict(sorted(Counter(extents).items())),
                linear_input_bytes=traffic, stack_operands=0, opcodes=dict(ops))

prior = read(Path("short-sparse-key-gate-proof/results.json"))
prior_large = read(Path("streamed-padding-keys-proof/results.json"))
if args.timed:
    primary = read(Path(stem + "-matched/plan.json"))
    timing = read(Path(stem + "-matched/results.json"))
    primary_path = Path(stem + "-matched/observations.jsonl")
    assert timing["plan_sha256"] == digest(Path(stem + "-matched/plan.json"))
    assert timing["observation_sha256"] == digest(primary_path)
    observations = [json.loads(line) for line in primary_path.read_text().splitlines()]
    schedule = [(block, *item) for block, items in enumerate(primary["schedule"]) for item in items]
    assert len(observations) == len(schedule) == 2880
    groups = Counter()
    samples = defaultdict(list)
    for row, event in zip(observations, schedule, strict=True):
        assert (row["block"], row["lane"], row["case"], row["order"]) == event
        assert list(row["time_ns"]) == list(row["order"])
        groups[row["lane"], row["case"], "".join(row["order"])] += 1
        samples[row["lane"], row["case"]].append(row["time_ns"])
    assert len(groups) == 360 and set(groups.values()) == {8}
    assert len(samples) == 60
    actors = primary["actors"]
    for (lane, case), observations in samples.items():
        verify_ratios(observations, timing[lane]["cases"][case])
        a, b, c = (actors[lane][case][role] for role in "ABC")
        assert (a["binary_sha256"] != b["binary_sha256"]) == (case in cases)
        assert all(digest(Path(r["path"], r["binary"])) == r["binary_sha256"] for r in (a,b,c))

records = {}
for case in sorted(cases):
    size = case.split("/")[-1]
    folder = proof / size
    folder.mkdir(parents=True, exist_ok=True)
    a = Path(parent + "-qualified", case, "original/entry.o")
    b = Path(stem + "-probe-objects", case, "entry.o")
    before = (prior_large if size == "large" else prior)[case]["after"]
    assert digest(a) == before["sha"] and digest(b) == changes[case]["sha256"]
    target_words = {}
    for role, obj in (("A", a), ("B", b)):
        text = listing(obj)
        (folder / (role + "-object.asm")).write_text(text)
        base, target_words[role] = words(text)
        assert base == 0
    counter = short if args.short else dense
    result = counter(case, decode((folder / "B-object.asm").read_text()), before["proof"])
    result["leaf_bytes"] = 4 * len(target_words["B"])
    old = before.get("full", before.get("rows"))
    if size == "large":
        old = {**old, "value_loads": old["gathers"], "writes": old["rows"]}
    print(case, "row instructions", old["instructions"], result["instructions"],
          "gathers", old["value_loads"], result["gathers"], flush=True)
    record = dict(baseline=before, candidate=result)
    if args.timed:
        diag = Path(stem + "-placement-" + size)
        alternate = read(diag / "plan.json")
        alt_results = read(diag / "results.json")
        assert alternate["diagnostic_of_sha256"] == digest(Path(stem + "-matched/results.json"))
        assert alt_results["plan_sha256"] == digest(diag / "plan.json")
        assert alt_results["observations_sha256"] == digest(diag / "observations.jsonl")
        raw_alternate = [json.loads(line) for line in (diag / "observations.jsonl").read_text().splitlines()]
        expected_alternate = [(i, lane, pad, order) for i, row in enumerate(alternate["schedule"])
                              for lane, pad, order in row]
        assert len(raw_alternate) == len(expected_alternate) == 192
        counts = Counter()
        samples = defaultdict(list)
        for row, event in zip(raw_alternate, expected_alternate, strict=True):
            assert (row["block"], row["boundary"], row["placement"], row["order"]) == event
            assert list(row["time_ns"]) == list(row["order"])
            counts[row["boundary"], row["placement"], "".join(row["order"])] += 1
            samples[row["boundary"], row["placement"]].append(row["time_ns"])
        assert len(counts) == 24 and set(counts.values()) == {8}
        assert len(samples) == 4
        for (lane, pad), observations in samples.items():
            verify_ratios(observations, alt_results[lane]["placement"][f"{pad:04x}"])
        checks = {lane + "/primary": primary["actors"][lane][case] for lane in ("whole", "entry")}
        checks.update(alternate["actors"])
        record["timed"] = {}
        for event, actors in checks.items():
            root_addresses, leaf_addresses = {}, {}
            for role in "AB":
                actor = actors[role]
                path = Path(actor["path"], actor["binary"])
                assert digest(path) == actor["binary_sha256"]
                assert digest(path.parent / "entry.o") == digest(a if role == "A" else b)
                text = listing(path)
                (folder / (role + "-" + event.replace("/", "-") + ".asm")).write_text(text)
                leaf_address, actual = words(text)
                assert actual[:len(target_words[role])] == target_words[role]
                root_addresses[role] = actor["entry_address"]
                leaf_addresses[role] = leaf_address
            assert len(set(root_addresses.values())) == len(set(leaf_addresses.values())) == 1
            record["timed"][event] = dict(root=root_addresses, leaf=leaf_addresses)
    records[case] = record
write(proof / "results.json", records)
