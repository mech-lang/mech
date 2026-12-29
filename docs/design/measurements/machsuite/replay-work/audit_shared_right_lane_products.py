"""Audit the shared-right Backprop schedule and the exact timed machine words."""
from argparse import ArgumentParser
from collections import Counter, defaultdict
import json
from pathlib import Path
import re
from statistics import median
import subprocess

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write
from time_recovered_matrix import KEYS, PAIRS

ROOT_SYMBOL = "_mech_compact_closed_v2"
SIZES = ("small", "stock", "large")
LANES = ("whole", "entry")
REGISTER = re.compile(r"v(\d+)(?:\[([01])\])?")
WORDS = re.compile(r"(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+")


def machine_words(assembly):
    words = WORDS.findall(assembly)
    start = int(words[0][0], 16)
    return start, {int(addr, 16) - start: word for addr, word in words}


def disassemble(binary):
    return subprocess.check_output(
        [OBJDUMP, "-d", "--disassemble-symbols=" + ROOT_SYMBOL, binary], text=True
    )


def identify(asm):
    expected = Counter({"ldr": 5, "fmul.2d": 4, "uzp1.2d": 2, "uzp2.2d": 2,
                        "fadd.2d": 4, "add": 2, "sub": 1, "cbnz": 1})
    return [(lo, hi) for lo, hi, c in loops(asm) if c == expected]


def check_dependencies(asm, lo, hi, schedule, expected_spills=0):
    result = {}
    applied = Counter()
    shared = None
    spills = 0
    for pc in range(lo, hi + 4, 4):
        op, args = asm[pc]
        if re.search(r"\bsp\b", args):
            assert op == "ldr" and re.fullmatch(r"x\d+, \[sp, #0x[0-9a-f]+\]", args), (op, args)
            spills += 1
            continue
        regs = REGISTER.findall(args)
        if op == "ldr":
            dst = re.match(r"q(\d+), (.*)", args)
            if shared is None:
                shared = dst.group(1)
                result[shared] = "shared"
            else:
                result[dst.group(1)] = "row"
        if op.startswith("uzp"):
            dst, left, right = [r for r, lane in regs if not lane]
            expected = "row" if schedule == "indexed" else "product"
            assert result[left] == result[right] == expected, (pc, op, args)
            result[dst] = "term" if schedule == "indexed" else "addition"
        if op.startswith("fmul"):
            (dst, _), (left, _), (right, lane) = regs
            assert right == shared and result[right] == "shared", (pc, op, args)
            if schedule == "indexed":
                assert result[left] == "term" and lane
                applied[lane] += 1
            else:
                assert result[left] == "row" and not lane
            result[dst] = "addition" if schedule == "indexed" else "product"
        if op.startswith("fadd"):
            (dst, _), (_, _), (rhs, _) = regs
            assert result[rhs] == "addition", (pc, op, args)
            result[dst] = "sum"
    assert spills == expected_spills
    assert applied == (Counter({"0": 2, "1": 2}) if schedule == "indexed" else Counter())


def inspect(trial, parent):
    proof = Path(trial + "-proof")
    proof.mkdir(exist_ok=True)
    probes = read(Path(trial + "-probe-objects/results.json"))
    assert len(probes) == 30
    assert {case for case, item in probes.items() if item["changed"]} == {
        "backprop/" + size for size in SIZES
    }
    saved = {}
    for size in SIZES:
        case = "backprop/" + size
        source = {
            "A": Path(parent + "-qualified", case, "original", "entry.o"),
            "B": Path(trial + "-probe-objects", case, "entry.o"),
        }
        saved[case] = {}
        for role, file in source.items():
            root_text = disassemble(file)
            (proof / (size + "-" + role + ".asm")).write_text(root_text)
            asm = decode(root_text)
            regions = identify(asm)
            assert len(regions) == 5, (role, case, regions)
            _, words = machine_words(root_text)
            for lo, hi in regions:
                check_dependencies(asm, lo, hi, "indexed" if role == "B" else "ordinary")
            saved[case][role] = dict(
                object_sha256=digest(file), regions=regions,
                words={pc: words[pc] for lo, hi in regions for pc in range(lo, hi + 4, 4)},
            )
        assert saved[case]["B"]["object_sha256"] == probes[case]["sha256"]
        assert saved[case]["A"]["regions"] == saved[case]["B"]["regions"]
        assert len(saved[case]["A"]["words"]) == 105
        print(case, "five matched 21-instruction loops", flush=True)
    write(proof / "emitted.json", saved)


def audit_timed(actors, expected, receipt):
    assert actors["A"]["entry_address"] == actors["B"]["entry_address"]
    for role, a in actors.items():
        binary = Path(a["path"], a["binary"])
        assert digest(binary) == a["binary_sha256"]
        if role == "C":
            continue
        proof = expected[role]
        assert digest(Path(a["path"], "entry.o")) == proof["object_sha256"]
        position, words = machine_words(disassemble(binary))
        assert position == a["entry_address"]
        assert all(words[int(pc)] == word for pc, word in proof["words"].items())
        receipt[role] = dict(object_sha256=proof["object_sha256"], binary_sha256=a["binary_sha256"],
                             loops=[hex(position + lo) for lo, _ in proof["regions"]],
                             checked_words=len(proof["words"]))


def observations(path, plan, placement=False, holdout=False):
    samples = [json.loads(line) for line in (path / "observations.jsonl").read_text().splitlines()]
    schedule = [(i, *entry) for i, block in enumerate(plan["schedule"]) for entry in block]
    per_block = 18 if holdout else 4 if placement else 60
    assert len(samples) == len(schedule) == 48 * per_block
    grouped = defaultdict(list)
    for (block, lane, case, order), row in zip(schedule, samples, strict=True):
        selector = row["placement"] if placement else row["case"]
        boundary = row["boundary"] if placement or holdout else row["lane"]
        times = row["duration_ns"] if holdout else row["time_ns"]
        assert (row["block"], boundary, selector, row["order"]) == (block, lane, case, order)
        assert list(times) == list(order)
        grouped[lane, case].append(times)
    return grouped


def verify_ratios(rows, expected):
    assert len(rows) == 48 and sorted(Counter("".join(row) for row in rows).values()) == [8] * 6
    midpoint = {role: median(row[role] for row in rows) for role in "ABC"}
    for field, (a, b) in zip(KEYS, PAIRS, strict=True):
        assert midpoint[a] / midpoint[b] == expected[field]["ratio"]


def verify(trial):
    proof = Path(trial + "-proof")
    emitted = read(proof / "emitted.json")
    path = Path(trial + "-matched")
    plan = read(path / "plan.json")
    result = read(path / "results.json")
    assert result["plan_sha256"] == digest(path / "plan.json")
    assert result["observation_sha256"] == digest(path / "observations.jsonl")
    rows = observations(path, plan, False)
    assert len(rows) == 60
    receipts = {"primary": {}, "placements": {}}
    for (lane, case), samples in rows.items():
        verify_ratios(samples, result[lane]["cases"][case])
        actors = plan["actors"][lane][case]
        changed = actors["A"]["binary_sha256"] != actors["B"]["binary_sha256"]
        assert changed == (case in emitted)
        if changed:
            receipt = receipts["primary"][lane + "/" + case] = {}
            audit_timed(actors, emitted[case], receipt)
        else:
            for a in actors.values():
                assert digest(Path(a["path"], a["binary"])) == a["binary_sha256"]
    assert {tuple(x) for x in plan["matched_entry_placements"]} == {
        (lane, case) for lane in LANES for case in emitted
    }
    print("Primary", sum(map(len, rows.values())), "triplets verified", flush=True)
    for size in SIZES:
        case = "backprop/" + size
        p = Path(trial + "-placement-" + size)
        placement = read(p / "plan.json")
        data = read(p / "results.json")
        assert data["plan_sha256"] == digest(p / "plan.json")
        assert data["observations_sha256"] == digest(p / "observations.jsonl")
        assert placement["diagnostic_of_sha256"] == digest(path / "results.json")
        assert placement["case"] == case
        assert all(placement[who] == result[who] for who in ("baseline", "candidate"))
        batches = observations(p, placement, True)
        assert set(batches) == {(lane, offset) for lane in LANES for offset in (0x2e00, 0x2e80)}
        for (lane, pad), samples in batches.items():
            key = lane + "/" + format(pad, "04x")
            actors = placement["actors"][key]
            assert actors["C"] == plan["actors"][lane][case]["C"]
            assert actors["A"]["entry_address"] % 0x4000 == pad
            verify_ratios(samples, data[lane]["placement"][format(pad, "04x")])
            receipt = receipts["placements"][case + "/" + key] = {}
            audit_timed(actors, emitted[case], receipt)
        print(case, sum(map(len, batches.values())), "alternate triplets verified", flush=True)
    write(proof / "timed.json", receipts)


def verify_holdout(trial):
    from report_matched_iteration import verified

    path = Path(trial + "-holdout-matched")
    selection = Path(trial + "-selection.json")
    data = verified(path, selection, holdout=True)
    plan = read(path / "plan.json")
    qualification = Path(trial + "-holdout-qualified/qualification.json")
    assert plan["qualification_sha256"] == digest(qualification)
    cases = read(qualification)["cases"]
    assert len(cases) == 9
    rows = observations(path, plan, holdout=True)
    changed = []
    receipt = {}
    for (lane, case), times in rows.items():
        verify_ratios(times, data[lane]["cases"][case])
        actors = plan["actors"][case][lane]
        for role, actor in actors.items():
            binary = Path(actor["path"], actor["binary"])
            assert digest(binary) == actor["binary_sha256"]
            if role == "C":
                assert actor == cases[case]["C"][lane]
                continue
            pick = cases[case]["accepted" if role == "A" else "candidate"]
            sha = digest(Path(actor["path"], "entry.o"))
            assert sha == pick["original"]["object_sha256"] == pick["decoded"]["object_sha256"]
        if actors["A"]["binary_sha256"] != actors["B"]["binary_sha256"]:
            assert actors["A"]["entry_address"] == actors["B"]["entry_address"]
            changed.append([lane, case])
        receipt[lane + "/" + case] = {role: a["binary_sha256"] for role, a in actors.items()}
    assert sorted(changed) == sorted(plan["matched_entry_placements"])
    write(Path(trial + "-proof/holdout.json"), dict(actors=receipt, relinked=changed))
    print("Frozen holdout", sum(map(len, rows.values())), "triplets verified", flush=True)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("trial")
    cli.add_argument("parent")
    mode = cli.add_mutually_exclusive_group()
    mode.add_argument("--timed", action="store_true")
    mode.add_argument("--holdout", action="store_true")
    args = cli.parse_args()
    if args.holdout:
        verify_holdout(args.trial)
    elif args.timed:
        verify(args.trial)
    else:
        inspect(args.trial, args.parent)
