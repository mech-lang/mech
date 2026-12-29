"""Diagnose measured changes using relinked workers at equal entry placements."""
from argparse import ArgumentParser
from collections import defaultdict
from itertools import permutations
from pathlib import Path
from random import Random
import json
import re
import shutil
import subprocess

from recover_workers import CLANG, LANES, ROOT, digest, expected, outputs, read, run, write
from time_recovered_matrix import KEYS, geomean, measures, sample

CASE = "spmv/stock"
ENTRY = "_mech_compact_closed_v2"
PAD = "_machsuite_placement_prefix"
PAGE = 0x4000
PLACEMENTS = (0x2E00, 0x2E80)
BLOCKS = 48
SEED = 11_694_518
NM = Path(CLANG).with_name("llvm-nm")


def entry_address(binary):
    stdout = subprocess.check_output([str(NM), "-n", str(binary)], text=True)
    [address] = re.findall(rf"^([0-9a-f]+) [tT] {ENTRY}$", stdout, flags=re.M)
    return int(address, 16)


def worker(source, role, boundary, pad, out, fixture, expected_object):
    path = out / f"{pad:04x}" / boundary / role
    path.mkdir(parents=True)
    for file in ("entry.o", boundary + ".rs", "packets.rs"):
        shutil.copyfile(source / file, path / file)
    shutil.copytree(source / "compact_runtime", path / "compact_runtime")
    assert digest(path / "entry.o") == expected_object
    (path / "placement.s").write_text(
        f".text\n.p2align 14\n.globl {PAD}\n{PAD}:\n"
        f".fill {pad // 4}, 4, 0xd4200000\n.subsections_via_symbols\n"
    )
    (path / "order.txt").write_text(f"{PAD}\n{ENTRY}\n")
    run([CLANG, "-arch", "arm64", "-c", "placement.s", "-o", "placement.o"], path, "placement-build")
    link = read(source / (boundary + "-link.json"))
    link += ["-C", "link-arg=placement.o", "-C", "link-arg=-Wl,-order_file,order.txt",
             "-C", f"link-arg=-Wl,-u,{PAD}"]
    write(path / "link.json", link)
    run(link, path, "link")
    binary = "mech-" + boundary
    address = entry_address(path / binary)
    assert address % PAGE == pad % PAGE, (role, boundary, hex(address), hex(pad))
    word_digest = outputs(run(["./" + binary, "check"], path, "check").splitlines(), fixture)
    return dict(path=str(path), binary=binary, binary_sha256=digest(path / binary),
                output_sha256=word_digest, entry_address=address, object_sha256=expected_object)


def compare(out, baseline, candidate, measured, case, placements):
    measurement = read(measured)
    roles = {"A": baseline, "B": candidate}
    frozen = {role: read(path / "qualification.json")[case]["original"] for role, path in roles.items()}
    control = read(ROOT / "recovered-c-frozen/qualification.json")[case]
    assert digest(Path(control["path"]) / control["binary"]) == control["binary_sha256"]
    fixture = expected(case)
    pairs = [(lane, pad) for lane in LANES for pad in placements]
    actors = {}
    for boundary, pad in pairs:
        cohort = {"C": control}
        for role, path in roles.items():
            q = frozen[role]
            result = worker(path / case / "original", role, boundary, pad, out, fixture, q["object_sha256"])
            assert result["output_sha256"] == q["qualified"][boundary]["output_sha256"]
            cohort[role] = result
        assert cohort["A"]["entry_address"] == cohort["B"]["entry_address"]
        actors[boundary, pad] = cohort
        print(boundary, hex(pad), "qualified equal entry addresses", flush=True)
    rng = Random(SEED)
    orders = {}
    for key in pairs:
        roles = ["".join(order) for order in permutations("ABC")] * (BLOCKS // 6)
        rng.shuffle(roles)
        orders[key] = roles
    plan = []
    for block in range(BLOCKS):
        visits = pairs.copy()
        rng.shuffle(visits)
        plan.append([(boundary, pad, orders[boundary, pad][block]) for boundary, pad in visits])
    write(out / "plan.json", dict(case=case, baseline=measurement["baseline"], candidate=measurement["candidate"],
                                  diagnostic_of_sha256=digest(measured),
                                  blocks=BLOCKS, seed=SEED, schedule=plan,
                                  actors={f"{lane}/{pad:04x}": actors[lane, pad] for lane, pad in pairs}))
    rows = defaultdict(list)
    log = out / "observations.jsonl"
    with log.open("x") as fp:
        for block, steps in enumerate(plan):
            for lane, pad, order in steps:
                values = {role: sample(role, actors[lane, pad][role], lane, fixture) for role in order}
                rows[lane, pad].append(values)
                print(json.dumps(dict(block=block, boundary=lane, placement=pad, order=order, time_ns=values)),
                      file=fp, flush=True)
    rng = Random(SEED + 1)
    draws = [rng.choices(range(BLOCKS), k=BLOCKS) for _ in range(10_000)]
    result = {"plan_sha256": digest(out / "plan.json"), "observations_sha256": digest(log)}
    for lane in LANES:
        by_placement = {f"{pad:04x}": measures(rows[lane, pad], draws) for pad in placements}
        mean = {key: geomean(items[key]["ratio"] for items in by_placement.values()) for key in KEYS}
        result[lane] = dict(geometric_mean=mean, placement=by_placement)
        print(lane, mean, flush=True)
    write(out / "results.json", result)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path)
    parser.add_argument("--baseline", type=Path, default=ROOT / "recovered-candidate")
    parser.add_argument("--candidate", type=Path, default=ROOT / "range-qualified")
    parser.add_argument("--measurement", type=Path, default=ROOT / "range-matched/results.json")
    parser.add_argument("--case", default=CASE)
    parser.add_argument("--placement", action="append", type=lambda p: int(p, 0))
    args = parser.parse_args()
    placements = args.placement or PLACEMENTS
    assert len(set(placements)) == len(placements) and all(0 < p < PAGE and p % 128 == 0 for p in placements)
    compare(args.out.resolve(), args.baseline.resolve(), args.candidate.resolve(),
            args.measurement.resolve(), args.case, placements)
