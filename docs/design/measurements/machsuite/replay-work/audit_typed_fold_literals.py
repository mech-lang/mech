"""Bind the typed literal setup and hot loops to the exact timed objects."""
from collections import Counter
from pathlib import Path
import sys

from attribute_window import decode, loops
from audit_shared_right_lane_products import (
    audit_timed, disassemble, machine_words, observations, verify_ratios,
)
from recover_workers import digest, read, write

IMMEDIATES = {"0x3ff0000000000000", "0x3ff8000000000000", "0x4000000000000000"}
FLOAT_IMMEDIATES = {"1.00000000", "1.50000000", "2.00000000"}
SIZES = ("small", "stock", "large")


def core_region(code):
    return min((r for r in loops(code) if r[2]["fdiv.2d"]),
               key=lambda r: r[1] - r[0])


def encoding_sites(code, role):
    sites = {}
    for pc, (op, arg) in code.items():
        _, _, value = arg.partition("#")
        immediate = value.split()[0] if value else ""
        if role == "B":
            if (op == "fmov.2d") and immediate in FLOAT_IMMEDIATES:
                sites[pc] = 1
        elif op == "mov" and immediate in IMMEDIATES:
            reg = arg.split(",")[0]
            dest, _, copy = code[pc + 4][1].partition(", ")
            if (code[pc + 4][0] == "fmov" and copy == reg and
                    code[pc + 8][0] == "dup.2d" and
                    code[pc + 8][1].endswith(f"v{dest[1:]}[0]")):
                sites[pc] = 3
    return sites


def check_root_region(binary, fact, role):
    position, code = machine_words(disassemble(binary))
    expected = {int(pc): word for pc, word in fact[role]["words"].items()}
    actual = {pc: code[pc] for pc in expected}
    assert actual == expected, (binary, role)
    return position, actual


def inspect(stem, previous):
    path = Path(stem + "-proof")
    path.mkdir(exist_ok=True)
    probes = read(Path(stem + "-probe-objects/results.json"))
    cases = {case for case, row in probes.items() if row["changed"]}
    assert cases == {f"{name}/{size}" for name in ("md", "md-grid") for size in SIZES}
    saved = {}
    for case in sorted(cases):
        files = {"A": Path(previous + "-qualified", case, "original", "entry.o"),
                 "B": Path(stem + "-probe-objects", case, "entry.o")}
        fact = dict(arithmetic={}, objects={role: digest(f) for role, f in files.items()})
        assert fact["objects"]["B"] == probes[case]["sha256"]
        for role, f in files.items():
            asm = disassemble(f)
            (path / f"{case.replace('/', '-')}-{role}.asm").write_text(asm)
            code = decode(asm)
            _, words = machine_words(asm)
            lo, hi, hist = core_region(code)
            fact["arithmetic"][role] = dict(first=lo, last=hi, instructions=sum(hist.values()))
            sites = encoding_sites(code, role)
            if case.startswith("md-grid/"):
                preheader = {pc: width for pc, width in sites.items() if lo - 48 <= pc < lo}
                assert len(preheader) == 3, (case, role, lo, preheader)
            else:
                preheader = sites
                assert len(preheader) == 3, (case, role, preheader)
            literal_pcs = {pc for base, width in preheader.items()
                           for pc in range(base, base + width * 4, 4)}
            region = set(range(lo, hi + 4, 4)) | literal_pcs
            fact[role] = dict(object_sha256=digest(f), regions=[[lo, hi]],
                              words={pc: words[pc] for pc in sorted(region)},
                              literal_setup=sorted(literal_pcs), ops=hist)
        assert len(fact["A"]["literal_setup"]) == 9
        assert len(fact["B"]["literal_setup"]) == 3
        for op in ("fdiv.2d", "fadd.2d", "fmul.2d", "fsub.2d"):
            assert fact["A"]["ops"][op] == fact["B"]["ops"][op], (case, op)
        saved[case] = fact
        print(case, "9 → 3 literal setup instructions", flush=True)
    write(path / "emitted.json", saved)


def verify(stem):
    proof = Path(stem + "-proof")
    data = read(proof / "emitted.json")
    primary = Path(stem + "-matched")
    plan = read(primary / "plan.json")
    results = read(primary / "results.json")
    assert results["plan_sha256"] == digest(primary / "plan.json")
    assert results["observation_sha256"] == digest(primary / "observations.jsonl")
    matches = {"primary": {}, "alternate": {}}
    for (lane, case), times in observations(primary, plan).items():
        actors = plan["actors"][lane][case]
        verify_ratios(times, results[lane]["cases"][case])
        assert (actors["A"]["binary_sha256"] != actors["B"]["binary_sha256"]) == (case in data)
        if case in data:
            receipt = matches["primary"][f"{lane}/{case}"] = {}
            audit_timed(actors, data[case], receipt)
        else:
            assert all(digest(Path(a["path"], a["binary"])) == a["binary_sha256"]
                       for a in actors.values())
    assert len(matches["primary"]) == len(data) * 2
    for case, fact in data.items():
        folder = Path(stem + "-placement-" + case.replace("/", "-"))
        other = read(folder / "plan.json")
        outcome = read(folder / "results.json")
        assert outcome["plan_sha256"] == digest(folder / "plan.json")
        assert outcome["observations_sha256"] == digest(folder / "observations.jsonl")
        assert other["diagnostic_of_sha256"] == digest(primary / "results.json")
        for (lane, pad), times in observations(folder, other, placement=True).items():
            offset = f"{pad:04x}"
            actors = other["actors"][lane + "/" + offset]
            assert actors["C"] == plan["actors"][lane][case]["C"]
            verify_ratios(times, outcome[lane]["placement"][offset])
            receipt = matches["alternate"][f"{lane}/{case}/{offset}"] = {}
            audit_timed(actors, fact, receipt)
    assert len(matches["alternate"]) == len(data) * 4
    write(proof / "timed.json", matches)
    print(f"2880 primary and {len(data) * 192} fixed-placement triplets verified.", flush=True)


if __name__ == "__main__":
    stem, previous, *options = sys.argv[1:]
    if options:
        verify(stem)
    else:
        inspect(stem, previous)
