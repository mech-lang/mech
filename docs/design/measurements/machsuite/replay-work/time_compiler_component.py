"""Measure the accepted compiler, its provisional change, and the follow-up together."""
from argparse import ArgumentParser
from collections import defaultdict
from itertools import permutations
from pathlib import Path
from random import Random
import json
import os

from check_sparse_placement import PAGE, entry_address, worker
from recover_workers import FROZEN, LANES, digest, expected, write
from time_recovered_matrix import KEYS, geomean, measures, prepare, sample

BLOCKS = 48
SEED = 11_703_496


def describe(compiler):
    revision = (compiler / "commit").read_text().strip()
    assert len(revision) == 40
    return dict(commit=revision, sha256=digest(compiler / "candidate-driver"))


def control_entry_placement(actors, cases, fixtures, out):
    for (lane, case), roles in actors.items():
        if case not in cases:
            continue
        original = Path(roles["A"]["path"]) / roles["A"]["binary"]
        pad = entry_address(original) % PAGE
        assert 0 < pad < PAGE and pad % 128 == 0
        for role in "APB":
            prior = roles[role]
            source = Path(prior["path"])
            placed = worker(source, role, lane, pad, out / case, fixtures[case],
                            digest(source / "entry.o"))
            assert placed["output_sha256"] == prior["output_sha256"]
            roles[role] = placed
        assert len({roles[role]["entry_address"] for role in "APB"}) == 1
        print(case, lane, "qualified matched entry placement", hex(roles["A"]["entry_address"]), flush=True)


def compare(accepted, parent, candidate, compilers, out, matched_cases):
    actors = prepare(accepted, candidate)
    provisional = prepare(parent, candidate)
    assert set(actors) == set(provisional)
    for pair, actor in actors.items():
        assert actor["C"] == provisional[pair]["C"] and actor["B"] == provisional[pair]["B"]
        actor["P"] = provisional[pair]["A"]
    names = list(FROZEN["fixtures"])
    pairs = [(lane, case) for lane in LANES for case in names]
    assert len(names) == 30 and set(pairs) == set(actors)
    assert set(matched_cases) <= set(names)
    drivers = {role: describe(folder) for role, folder in zip("APB", compilers, strict=True)}
    assert len({driver["commit"] for driver in drivers.values()}) == 3
    rng = Random(SEED)
    order = {}
    for pair in pairs:
        choices = ["".join(steps) for steps in permutations("APBC")] * (BLOCKS // 24)
        rng.shuffle(choices)
        order[pair] = choices
    schedule = []
    for block in range(BLOCKS):
        visits = pairs.copy()
        rng.shuffle(visits)
        schedule.append([(lane, case, order[lane, case][block]) for lane, case in visits])
    revisions = dict(baseline=drivers["A"]["commit"], parent=drivers["P"]["commit"],
                     candidate=drivers["B"]["commit"])
    out.mkdir()
    fixtures = {case: expected(case) for case in names}
    control_entry_placement(actors, matched_cases, fixtures, out / "placements")
    plan = dict(**revisions, blocks=BLOCKS, seed=SEED, scope=names, schedule=schedule, drivers=drivers,
                actors={lane: {case: actors[lane, case] for case in names} for lane in LANES},
                boundaries=FROZEN["protocol"], clang_flags=FROZEN["clang_flags"],
                same_entry_placement=matched_cases, load_at_start=os.getloadavg())
    write(out / "plan.json", plan)
    data = defaultdict(list)
    observations = out / "observations.jsonl"
    with observations.open("x") as log:
        for block, sequence in enumerate(schedule):
            for lane, case, roles in sequence:
                times = {role: sample(role, actors[lane, case][role], lane, fixtures[case]) for role in roles}
                data[lane, case].append(times)
                print(json.dumps(dict(block=block, lane=lane, case=case, order=roles, time_ns=times)),
                      file=log, flush=True)
            if (block + 1) % 8 == 0:
                print(f"{block + 1}/{BLOCKS} matched blocks, all four outputs verified", flush=True)
    rng = Random(SEED + 1)
    draws = [rng.choices(range(BLOCKS), k=BLOCKS) for _ in range(10_000)]
    result = dict(**revisions, plan_sha256=digest(out / "plan.json"),
                  observation_sha256=digest(observations), from_parent={})
    for lane in LANES:
        for comparator, target in (("A", result), ("P", result["from_parent"])):
            cases = {}
            for case in names:
                ordered = [{"A": row[comparator], "B": row["B"], "C": row["C"]} for row in data[lane, case]]
                cases[case] = measures(ordered, draws)
            by_size = {size: {key: geomean(values[key]["ratio"] for case, values in cases.items()
                                          if case.endswith("/" + size)) for key in KEYS}
                       for size in ("small", "stock", "large")}
            target[lane] = dict(cases=cases, geometric_mean_by_size=by_size)
            means = {key: geomean(values[key]["ratio"] for values in cases.values()) for key in KEYS}
            print(lane, comparator, means, flush=True)
    write(out / "results.json", result)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for path in ("accepted", "parent", "candidate", "accepted_compiler", "parent_compiler",
                 "candidate_compiler", "out"):
        cli.add_argument(path, type=Path)
    cli.add_argument("--match-entry-placement", action="append", default=[])
    args = cli.parse_args()
    compare(args.accepted, args.parent, args.candidate,
            (args.accepted_compiler, args.parent_compiler, args.candidate_compiler),
            args.out, args.match_entry_placement)
