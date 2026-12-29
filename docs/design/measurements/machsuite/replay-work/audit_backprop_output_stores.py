"""Audit scalar publication after the existing four-row Backprop dots."""
from collections import Counter
from pathlib import Path
import sys

from attribute_window import decode
from audit_shared_right_lane_products import disassemble, machine_words
from recover_workers import digest, read, write

s = sys.argv[1]
emitted = read(Path(s + "-proof/emitted.json"))
plan = read(Path(s + "-matched/plan.json"))
attribution = read(Path(s + "-warm-profile/attribution.json"))
records = {}
expected = ["str", "mov", "add", "str", "add", "str", "mov", "add", "str"]
for case, group in emitted.items():
    source = Path(plan["actors"]["entry"][case]["A"]["path"], "entry.o")
    sha = digest(source)
    assert sha == group["A"]["object_sha256"]
    native = disassemble(source)
    decoded = decode(native)
    _, words = machine_words(native)
    proofs = []
    for loop, end in group["A"]["regions"]:
        sequence = [(pc, *decoded[pc]) for pc in range(end + 4, end + 40, 4)]
        if [op for _, op, _ in sequence] != expected:
            continue
        positions = [pc for pc, _, _ in sequence]
        assert all(op != "str" or arg.startswith("d") for _, op, arg in sequence)
        assert all(op != "mov" or arg.endswith("[1]") for _, op, arg in sequence)
        binaries = {}
        for lane in ("whole", "entry"):
            worker = plan["actors"][lane][case]["A"]
            binary = Path(worker["path"], worker["binary"])
            assert digest(binary) == worker["binary_sha256"]
            start, exact = machine_words(disassemble(binary))
            assert start == worker["entry_address"]
            assert all(words[pc] == exact[pc] for pc in positions)
            binaries[lane] = worker["binary_sha256"]
        kind = {period: next(body["samples"] for body in result["dot_loops"]
                             if body["start"] == hex(loop))
                for period, result in attribution.items()
                if period.startswith(case.split("/")[1] + "/A/")}
        proofs.append(dict(loop=hex(loop), instructions=sequence, verified_binaries=binaries,
                           linked_words={hex(pc): words[pc] for pc in positions},
                           warm_dot_samples=kind))
    assert len(proofs) == 3, case
    print(case, [v["loop"] for v in proofs], "four scalar stores, two lane extracts, three address additions")
    records[case] = dict(object_sha256=sha, groups=proofs)
write(Path(s + "-published-output-stores.json"), records)
