"""Bind the reached integer pack loops to the compiled and timed Mach-O words."""
from argparse import ArgumentParser
from pathlib import Path
import re
import subprocess

from attribute_window import decode, loops
from audit_shared_right_lane_products import machine_words, observations, verify_ratios
from profile_radix_hot_paths import OBJDUMP
from recover_workers import CLANG, digest, read, write


def disassemble(binary, symbol):
    return subprocess.check_output(
        [OBJDUMP, "-d", "--disassemble-symbols=" + symbol, binary],
        text=True,
    )


def leaf(obj):
    nm = Path(CLANG).with_name("llvm-nm")
    symbols = subprocess.check_output([nm, "-n", obj], text=True)
    for name in re.findall(r"(?m)^[0-9a-f]+ [tT] (_\.Lfn\d+)$", symbols):
        asm = disassemble(obj, name)
        if any(op.startswith("ld4") for op, _ in decode(asm).values()):
            return name, asm
    raise ValueError(f"no deinterleaving load in {obj}")


def classify(asm, deinterleaved):
    words = decode(asm)
    # The fast loop processes four packs. The signed loop has four
    # pairs of I64-to-I32 narrowing chains and four I32-to-I16 chains.
    matches = []
    for first, last, histogram in loops(words):
        loads = sum(n for op, n in histogram.items() if op.startswith("ld4"))
        narrows = sum(n for op, n in histogram.items() if op.startswith("sqxtn"))
        is_pack = loads == 4 and narrows == 0
        is_signed = loads == 0 and narrows == 24
        if (deinterleaved and is_pack) or (not deinterleaved and is_signed):
            matches.append((first, last, histogram))
    first, last, histogram = min(matches, key=lambda row: row[1] - row[0])
    reached = [words[pc] for pc in range(first, last + 1, 4)]
    assert all("[sp" not in operands for _, operands in reached)
    return dict(first=first, last=last, instructions=len(reached), ops=histogram)


def live_words(asm):
    start, words = machine_words(asm)
    ret = max(pc for pc, (op, _) in decode(asm).items() if op.startswith("ret"))
    return start, {pc: word for pc, word in words.items() if pc <= ret}

def numerical_loop(asm):
    for first, last, counts in loops(decode(asm)):
        products = sum(n for op, n in counts.items() if op.startswith(("smull", "smlal")))
        if products == 54:
            return {"first": first, "last": last, "instructions": sum(counts.values())}
    raise ValueError("no three-row arithmetic loop")


def preflight(stem, previous):
    folder = Path(stem + "-proof")
    folder.mkdir(exist_ok=True)
    probes = read(Path(stem + "-probe-objects/results.json"))
    cases = sorted(case for case, fact in probes.items() if fact["changed"])
    assert len(probes) == 30 and cases
    proof = {}
    for case in cases:
        old = Path(previous + "-qualified", case, "original", "entry.o")
        new = Path(stem + "-probe-objects", case, "entry.o")
        symbol, trial = leaf(new)
        prior = disassemble(old, symbol)
        assert digest(new) == probes[case]["sha256"]
        a = classify(prior, False)
        b = classify(trial, True)
        signed = classify(trial, False)
        assert signed["ops"].get("ldp") == a["ops"].get("ldp")
        for role, asm in (("A", prior), ("B", trial)):
            (folder / (case.replace("/", "-") + "-" + role + ".asm")).write_text(asm)
        inputs = read(Path("cases", case, "typed-inputs.json"))
        largest = [word for field in inputs.values() for word in field["values"]]
        proof[case] = dict(
            symbol=symbol, objects={"A": digest(old), "B": digest(new)},
            baseline=a, candidate=b, signed=signed,
            fixture_value_bounds=[min(largest), max(largest)],
            leaf_words={"A": live_words(prior)[1], "B": live_words(trial)[1]},
            arithmetic={"A": numerical_loop(prior), "B": numerical_loop(trial)},
        )
        print(case, a["instructions"], "→", b["instructions"],
              "instructions per group, signed", signed["instructions"],
              "fixture range", proof[case]["fixture_value_bounds"], flush=True)
    write(folder / "emitted.json", proof)


def checked_leaf(binary, fact, role):
    address, emitted = live_words(disassemble(binary, fact["symbol"]))
    expected = {int(pc): word for pc, word in fact["leaf_words"][role].items()}
    cold = fact.get("outlined_fallback") if role == "B" else None
    if cold:
        wide, words = live_words(disassemble(binary, cold["symbol"]))
        assert words == {int(pc): word for pc, word in cold["words"].items()}
        pc = cold["call_pc"]
        encoded = int(emitted[pc], 16)
        assert encoded >> 26 == int(expected[pc], 16) >> 26 == 0b100101
        displacement = (encoded & ((1 << 26) - 1)) << 2
        if displacement >= 1 << 27:
            displacement -= 1 << 28
        assert address + pc + displacement == wide, (binary, address, pc, wide)
        expected[pc] = emitted[pc]
    assert emitted == expected, (role, binary)
    return address, emitted

def audit_actors(actors, facts):
    links = {}
    for role, actor in actors.items():
        binary = Path(actor["path"], actor["binary"])
        assert digest(binary) == actor["binary_sha256"]
        if role == "C":
            continue
        assert digest(binary.with_name("entry.o")) == facts["objects"][role]
        address, emitted = checked_leaf(binary, facts, role)
        row = facts["baseline"] if role == "A" else facts["candidate"]
        links[role] = dict(leaf=hex(address), loop=hex(address + row["first"]),
                          arithmetic=hex(address + facts["arithmetic"][role]["first"]),
                          words=len(emitted), hash=actor["binary_sha256"])
    assert actors["A"]["entry_address"] == actors["B"]["entry_address"]
    return dict(entry=hex(actors["A"]["entry_address"]), links=links)


def verify(stem):
    folder = Path(stem + "-proof")
    facts = read(folder / "emitted.json")
    primary = Path(stem + "-matched")
    plan = read(primary / "plan.json")
    data = read(primary / "results.json")
    assert data["plan_sha256"] == digest(primary / "plan.json")
    assert data["observation_sha256"] == digest(primary / "observations.jsonl")
    main = observations(primary, plan)
    assert len(main) == 60
    proofs = {"primary": {}, "alternate": {}}
    for (lane, case), times in main.items():
        verify_ratios(times, data[lane]["cases"][case])
        actors = plan["actors"][lane][case]
        assert (actors["A"]["binary_sha256"] != actors["B"]["binary_sha256"]) == (case in facts)
        if case in facts:
            proofs["primary"][lane + "/" + case] = audit_actors(actors, facts[case])
        else:
            assert all(digest(Path(a["path"], a["binary"])) == a["binary_sha256"]
                       for a in actors.values())
    assert {tuple(row) for row in plan["matched_entry_placements"]} == {
        (lane, case) for case in facts for lane in ("entry", "whole")
    }
    print(sum(map(len, main.values())), "primary triplets verified", flush=True)
    for case, fact in facts.items():
        path = Path(stem + "-placement-" + case.replace("/", "-"))
        alternate = read(path / "plan.json")
        results = read(path / "results.json")
        assert results["plan_sha256"] == digest(path / "plan.json")
        assert results["observations_sha256"] == digest(path / "observations.jsonl")
        assert alternate["diagnostic_of_sha256"] == digest(primary / "results.json")
        assert alternate["case"] == case
        assert all(alternate[who] == data[who] for who in ("baseline", "candidate"))
        groups = observations(path, alternate, placement=True)
        assert set(groups) == {(lane, pad) for lane in ("whole", "entry") for pad in (0x2e00, 0x2e80)}
        for (lane, pad), times in groups.items():
            offset = f"{pad:04x}"
            actors = alternate["actors"][lane + "/" + offset]
            assert actors["C"] == plan["actors"][lane][case]["C"]
            assert actors["A"]["entry_address"] % 0x4000 == pad
            row = results[lane]["placement"][offset]
            verify_ratios(times, row)
            proofs["alternate"][case + "/" + lane + "/" + offset] = {
                "layout": audit_actors(actors, fact), "ratios": row,
            }
        print(case, sum(map(len, groups.values())), "alternate triplets verified", flush=True)
    write(folder / "timed.json", proofs)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--previous")
    args = parser.parse_args()
    if args.previous:
        preflight(args.stem, args.previous)
    else:
        verify(args.stem)
