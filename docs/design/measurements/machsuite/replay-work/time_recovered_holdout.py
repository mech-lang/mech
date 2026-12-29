"""Report transfer on the frozen stock holdout after optimization selection."""
from argparse import ArgumentParser
from collections import defaultdict
from pathlib import Path
from random import Random
import json
import math
import subprocess

from recover_holdout_workers import FIXTURES
from recover_workers import LANES, ROOT, digest, outputs, read, write
from time_recovered_matrix import KEYS, geomean, match_entry_placements, measures

PAIRED_BOOTSTRAP_SEED = 11_692_718


def sample(role, actor, fixture):
    command = ["./" + actor["binary"]]
    if role == "C":
        method = actor["method"]
        command += ["sample" if method == "old_entry" else method, *actor["arguments"]]
    else:
        command.append("sample")
    proc = subprocess.run(command, cwd=actor["path"], text=True, capture_output=True, check=True, timeout=180)
    if role == "C":
        records = [json.loads(line) for line in proc.stdout.splitlines()]
        assert len(records) == (1 if method == "old_entry" else 2)
        assert all(row["values"] == fixture["expected"] for row in records)
        assert all(row["elapsed_ns"] == 0 for row in records[:-1])
        elapsed = records[-1]["elapsed_ns"]
    else:
        word_digest, elapsed = outputs(proc.stdout.splitlines(), fixture, timed=True)
        assert word_digest == actor["output_sha256"]
    assert math.isfinite(elapsed) and elapsed > 0
    return elapsed


def time_holdout(work, out, selected, compiler, match_changed_entry=False):
    receipt = read(work / "qualification.json")
    assert receipt["selection_sha256"] == digest(selected)
    baseline, candidate = (receipt[role] for role in ("baseline", "candidate"))
    assert read(selected)["baseline"] == baseline and read(selected)["candidate"] == candidate
    assert (compiler / "commit").read_text().strip() == candidate
    old_plan = work / "holdout/measurement-holdout/plan.json"
    archived = read(old_plan)
    schedule = archived["schedule"]
    assert len(schedule) == archived["blocks"] == 48
    names = set(receipt["cases"])
    assert names == set(archived["actors"]) and len(names) == 9
    cases = {(lane, name) for name in names for lane in LANES}
    for block in schedule:
        assert len(block) == len(cases) and {(lane, case) for lane, case, _ in block} == cases
    actors = {}
    for lane, case in cases:
        row = receipt["cases"][case]
        actors[lane, case] = {"C": row["C"][lane],
                               "A": row["accepted"]["original"]["qualified"][lane],
                               "B": row["candidate"]["original"]["qualified"][lane]}
        for actor in actors[lane, case].values():
            assert digest(Path(actor["path"]) / actor["binary"]) == actor["binary_sha256"]
        c = actors[lane, case]["C"]
        assert c["archive_byte_identical"] and c["sanitizers_passed"]
        assert digest(Path(c["arguments"][0])) == c["input_sha256"]
    inputs = {name: read(FIXTURES / name / "typed-fixture.json") for name in names}
    out.mkdir()
    matched = match_entry_placements(actors, inputs, out / "placements") if match_changed_entry else []
    plan = {**archived, "baseline": baseline, "candidate": candidate, "selection_sha256": digest(selected),
            "schedule_source_sha256": digest(old_plan), "qualification_sha256": digest(work / "qualification.json"),
            "candidate_driver_sha256": digest(compiler / "candidate-driver"),
            "matched_entry_placements": matched,
            "actors": {name: {lane: actors[lane, name] for lane in LANES} for name in sorted(names)}}
    write(out / "plan.json", plan)
    rows = defaultdict(list)
    log = out / "observations.jsonl"
    with log.open("x") as fp:
        for block, orderings in enumerate(schedule):
            for lane, name, order in orderings:
                times = {role: sample(role, actors[lane, name][role], inputs[name]) for role in order}
                rows[lane, name].append(times)
                entry = dict(block=block, boundary=lane, case=name, order=order, duration_ns=times)
                print(json.dumps(entry), file=fp, flush=True)
            if (block + 1) % 12 == 0:
                print(f"{block + 1}/48 matched holdout blocks verified", flush=True)
    rng = Random(PAIRED_BOOTSTRAP_SEED)
    draws = [rng.choices(range(len(schedule)), k=len(schedule)) for _ in range(10_000)]
    result = dict(baseline=baseline, candidate=candidate, plan_sha256=digest(out / "plan.json"),
                  observation_sha256=digest(log), selection_sha256=digest(selected))
    for lane in LANES:
        outcomes = {name: measures(rows[lane, name], draws) for name in sorted(names)}
        geo = {key: geomean(row[key]["ratio"] for row in outcomes.values()) for key in KEYS}
        result[lane] = dict(cases=outcomes, geometric_mean=geo)
        print(lane, geo, flush=True)
    write(out / "results.json", result)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("qualification_root", type=Path)
    cli.add_argument("out", type=Path)
    cli.add_argument("--selection", type=Path, default=ROOT / "literal-tail-owned-selection.json")
    cli.add_argument("--compiler", type=Path, default=ROOT / "candidate-compiler")
    cli.add_argument("--match-changed-entry", action="store_true")
    args = cli.parse_args()
    time_holdout(args.qualification_root, args.out, args.selection, args.compiler, args.match_changed_entry)
