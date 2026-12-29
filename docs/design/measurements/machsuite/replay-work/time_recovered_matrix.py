"""Collect a fresh matched comparison on the archived 30-case schedule."""
from argparse import ArgumentParser
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from itertools import permutations
from pathlib import Path
from random import Random
from statistics import median
import json
import math
import os
import subprocess

from recover_workers import CLANG, FROZEN, LANES, ROOT, TRIALS, digest, expected, outputs, read, write

KEYS = ("baseline", "candidate", "speedup")
PAIRS = (("A", "C"), ("B", "C"), ("A", "B"))


def prepare(accepted, candidate):
    references = read(ROOT / "recovered-c-frozen/qualification.json")
    before = read(accepted / "qualification.json")
    after = read(candidate / "qualification.json")
    assert set(before) == set(after) == set(references) == set(FROZEN["fixtures"])
    actors = {}
    for case, c in references.items():
        assert digest(Path(c["path"]) / c["binary"]) == c["binary_sha256"]
        assert digest(Path(c["arguments"][0])) == c["input_data_sha256"]
        for lane in LANES:
            matched = {"C": c}
            for role, qualification in (("A", before), ("B", after)):
                object_proof = qualification[case]["original"]
                actor = object_proof["qualified"][lane]
                assert digest(Path(actor["path"]) / "entry.o") == object_proof["object_sha256"]
                assert digest(Path(actor["path"]) / actor["binary"]) == actor["binary_sha256"]
                matched[role] = actor
            actors[lane, case] = matched
    return actors


def sample(role, actor, boundary, fixture):
    command = ["./" + actor["binary"]]
    command += [boundary, *actor["arguments"]] if role == "C" else ["sample"]
    proc = subprocess.run(command, cwd=actor["path"], capture_output=True, check=True, timeout=180)
    if role == "C":
        warm, actual = map(json.loads, proc.stdout.decode().splitlines())
        assert warm["elapsed_ns"] == 0 and warm["values"] == actual["values"] == fixture["expected"]
        elapsed = actual["elapsed_ns"]
    else:
        result_hash, elapsed = outputs(proc.stdout.decode().splitlines(), fixture, timed=True)
        assert result_hash == actor["output_sha256"]
    assert elapsed > 0 and math.isfinite(elapsed)
    return elapsed


def measures(rows, draws):
    hist = {role: [r[role] for r in rows] for role in "ABC"}
    for role, samples in hist.items():
        assert len(samples) == len(draws[0]), role
    point = {role: median(samples) for role, samples in hist.items()}
    estimates = {key: [] for key in KEYS}
    for draw in draws:
        values = {role: median(samples[index] for index in draw) for role, samples in hist.items()}
        for key, (num, den) in zip(KEYS, PAIRS):
            estimates[key].append(values[num] / values[den])
    result = {}
    for key, (num, den) in zip(KEYS, PAIRS):
        values = sorted(estimates[key])
        result[key] = dict(ratio=point[num] / point[den], ci95=[values[250], values[9749]])
    return result


def geomean(values):
    values = list(values)
    return math.exp(sum(map(math.log, values)) / len(values))


def match_entry_placements(actors, fixtures, output):
    from check_sparse_placement import PAGE, entry_address, worker

    changed = [pair for pair, roles in actors.items()
               if roles["A"]["binary_sha256"] != roles["B"]["binary_sha256"]]

    def relink(pair):
        lane, name = pair
        roles = actors[pair]
        baseline = Path(roles["A"]["path"]) / roles["A"]["binary"]
        offset = entry_address(baseline) % PAGE
        assert 0 <= offset < PAGE and offset % 128 == 0
        # Keep the padding symbol nonempty when the existing root starts
        # on a page boundary. A full page preserves exactly the same offset.
        offset = offset or PAGE
        matched = {}
        for role in "AB":
            original = roles[role]
            source = Path(original["path"])
            same_position = worker(source, role, lane, offset, output / name, fixtures[name],
                                   digest(source / "entry.o"))
            assert same_position["output_sha256"] == original["output_sha256"]
            matched[role] = same_position
        assert matched["A"]["entry_address"] == matched["B"]["entry_address"]
        print(name, lane, "qualified matched entry placement", hex(matched["A"]["entry_address"]), flush=True)
        return pair, matched

    with ThreadPoolExecutor(max_workers=3) as pool:
        for pair, matched in pool.map(relink, changed):
            actors[pair].update(matched)
    return [[lane, name] for lane, name in changed]


def measure(before, after, output, baseline_compiler, candidate_compiler, match_changed_entry=False):
    actors = prepare(before, after)
    schedule_source = TRIALS / "literal-tail-safe-matched/plan.json"
    archived = read(schedule_source)
    scope = archived["scope"]
    schedule = archived["schedule"]
    keys = {(lane, name) for lane in LANES for name in scope}
    assert set(actors) == keys and len(scope) == 30 and len(schedule) == archived["blocks"] == 48
    orders = defaultdict(list)
    for block in schedule:
        assert {(lane, name) for lane, name, _ in block} == keys and len(block) == len(keys)
        for lane, name, order in block:
            orders[lane, name].append(tuple(order))
    for order in permutations("ABC"):
        assert all(steps.count(order) == 8 for steps in orders.values())
    compiler_facts = {}
    for role, compiler in (("accepted", baseline_compiler), ("candidate", candidate_compiler)):
        commit = (compiler / "commit").read_text().strip()
        assert len(commit) == 40 and int(commit, 16) > 0
        compiler_facts[role] = dict(commit=commit, sha256=digest(compiler / "candidate-driver"))
    baseline = compiler_facts["accepted"]["commit"]
    candidate = compiler_facts["candidate"]["commit"]
    assert baseline != candidate
    outcome = {name: expected(name) for name in scope}
    output.mkdir()
    matched = match_entry_placements(actors, outcome, output / "placements") if match_changed_entry else []
    plan = dict(
        baseline=baseline, candidate=candidate, drivers=compiler_facts, scope=scope,
        schedule=schedule, blocks=len(schedule), seed=archived["seed"],
        schedule_source_sha256=digest(schedule_source), boundaries=archived["boundaries"],
        clang_flags=FROZEN["clang_flags"], clang=subprocess.check_output([CLANG, "--version"], text=True).splitlines()[0],
        actors={lane: {name: actors[lane, name] for name in scope} for lane in LANES},
        matched_entry_placements=matched,
        load_at_start=os.getloadavg(),
    )
    write(output / "plan.json", plan)
    data = defaultdict(list)
    with (output / "observations.jsonl").open("x") as log:
        for block, votes in enumerate(schedule):
            for lane, name, order in votes:
                times = {role: sample(role, actors[lane, name][role], lane, outcome[name]) for role in order}
                data[lane, name].append(times)
                print(json.dumps(dict(block=block, lane=lane, case=name, order=order, time_ns=times)),
                      file=log, flush=True)
            if (block + 1) % 8 == 0:
                print(f"{block + 1}/48 matched blocks, every output verified", flush=True)
    rng = Random(archived["seed"] - 501)
    indices = range(len(schedule))
    draws = [rng.choices(indices, k=len(indices)) for _ in range(10_000)]
    result = dict(baseline=baseline, candidate=candidate, plan_sha256=digest(output / "plan.json"),
                  observation_sha256=digest(output / "observations.jsonl"))
    for lane in LANES:
        rows = {name: measures(data[lane, name], draws) for name in scope}
        by_size = {}
        for size in ("small", "stock", "large"):
            by_size[size] = {key: geomean(rows[name][key]["ratio"] for name in scope if name.endswith("/" + size))
                             for key in KEYS}
        result[lane] = dict(cases=rows, geometric_mean_by_size=by_size)
        print(lane, by_size, flush=True)
    write(output / "results.json", result)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("--accepted", type=Path, default=ROOT / "recovered-accepted")
    cli.add_argument("--candidate", type=Path, default=ROOT / "recovered-candidate")
    cli.add_argument("--out", type=Path, required=True)
    cli.add_argument("--baseline-compiler", type=Path, default=ROOT / "accepted-compiler")
    cli.add_argument("--candidate-compiler", type=Path, default=ROOT / "candidate-compiler")
    cli.add_argument("--match-changed-entry", action="store_true")
    args = cli.parse_args()
    measure(args.accepted, args.candidate, args.out, args.baseline_compiler, args.candidate_compiler,
            args.match_changed_entry)
