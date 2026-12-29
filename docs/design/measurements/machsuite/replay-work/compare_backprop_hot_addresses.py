"""Align the most-sampled Backprop dot loop while keeping every instruction."""
from argparse import ArgumentParser
from collections import Counter, defaultdict
from itertools import permutations
from pathlib import Path
from random import Random
from statistics import median
import json

from align_macho_text import relink_source
from audit_shared_right_lane_products import disassemble, machine_words
from check_sparse_placement import PAGE, worker
from recover_workers import digest, expected, read, write
from time_recovered_matrix import KEYS, PAIRS, measures, sample

SIZES = ("small", "stock", "large")
LANES = ("whole", "entry")
BLOCKS = 48


def verify_words(actor, proof):
    binary = Path(actor["path"], actor["binary"])
    assert digest(binary) == actor["binary_sha256"]
    address, words = machine_words(disassemble(binary))
    assert address == actor["entry_address"]
    assert all(words[int(offset)] == word for offset, word in proof["words"].items())
    return address + proof["regions"][0][0]


def prepare(parent, trial, out, plan, emitted):
    actors = {}
    fixtures = {}
    placement = {}
    for size in SIZES:
        case = "backprop/" + size
        a, b = (emitted[case][role] for role in "AB")
        source = Path(trial + "-qualified", case, "original")
        assert digest(source / "entry.o") == b["object_sha256"]
        assert a["regions"][0][0] == 0xc0c0
        delta = a["regions"][0][0] - b["regions"][0][0]
        assert delta and delta % 4 == 0
        linked, modified = relink_source(source, out / size / "relink-source")
        fixtures[case] = expected(case)
        for lane in LANES:
            previous = plan["actors"][lane][case]
            assert previous["A"]["entry_address"] == previous["B"]["entry_address"]
            assert digest(Path(previous["A"]["path"], "entry.o")) == a["object_sha256"]
            assert digest(Path(parent + "-qualified", case, "original", "entry.o")) == a["object_sha256"]
            assert digest(Path(previous["C"]["path"], previous["C"]["binary"])) == previous["C"]["binary_sha256"]
            hot = verify_words(previous["A"], a)
            original_hot = verify_words(previous["B"], b)
            assert hot - original_hot == delta
            pad = previous["A"]["entry_address"] % PAGE + delta
            assert 0 < pad < PAGE
            relinked = worker(linked, "B", lane, pad, out / size / lane, fixtures[case], modified)
            assert relinked["output_sha256"] == previous["B"]["output_sha256"]
            assert verify_words(relinked, b) == hot
            actors[lane, case] = {**previous, "B": relinked}
            placement[lane + "/" + case] = dict(
                loop_address=hex(hot), original_candidate_loop_address=hex(original_hot),
                root_shift=delta, original_object_sha256=b["object_sha256"],
                alignment_only_object_sha256=modified, actors=actors[lane, case],
            )
            print(case, lane, f"matched loop at {hot:#x}", flush=True)
    return actors, fixtures, placement


def compare(parent, trial):
    measured = Path(trial + "-matched/results.json")
    inspected = Path(trial + "-proof/emitted.json")
    original = read(measured)
    plan = read(measured.with_name("plan.json"))
    out = Path(trial + "-dot-loop-placement").resolve()
    out.mkdir()
    actors, fixtures, workers = prepare(parent, trial, out, plan, read(inspected))
    rng = Random(5_619_713)
    orders = {case: ["".join(roles) for roles in permutations("ABC")] * 8 for case in actors}
    for order in orders.values():
        rng.shuffle(order)
    schedule = []
    for block in range(BLOCKS):
        cases = list(actors)
        rng.shuffle(cases)
        schedule.append([(lane, case, orders[lane, case][block]) for lane, case in cases])
    write(out / "plan.json", dict(
        baseline=original["baseline"], candidate=original["candidate"],
        primary_result_sha256=digest(measured), emitted_proof_sha256=digest(inspected),
        workers=workers, schedule=schedule,
    ))
    path = out / "observations.jsonl"
    with path.open("x") as log:
        for block, visits in enumerate(schedule):
            for lane, case, order in visits:
                values = {
                    role: sample(role, actors[lane, case][role], lane, fixtures[case]) for role in order
                }
                print(json.dumps(dict(block=block, lane=lane, case=case,
                                      order=order, time_ns=values)), file=log, flush=True)
    observed = [json.loads(line) for line in path.read_text().splitlines()]
    rows = defaultdict(list)
    ordered = [(i, *visit) for i, block in enumerate(schedule) for visit in block]
    assert len(observed) == len(ordered) == 288
    for (block, lane, case, order), row in zip(ordered, observed, strict=True):
        assert (row["block"], row["lane"], row["case"], row["order"]) == (block, lane, case, order)
        assert list(row["time_ns"]) == list(order)
        rows[lane, case].append(row["time_ns"])
    rng = Random(5_619_714)
    draws = [rng.choices(range(BLOCKS), k=BLOCKS) for _ in range(10_000)]
    results = {}
    for (lane, case), group in rows.items():
        assert len(group) == BLOCKS
        assert sorted(Counter("".join(order) for order in group).values()) == [8] * 6
        result = measures(group, draws)
        mid = {role: median(row[role] for row in group) for role in "ABC"}
        for name, (a, b) in zip(KEYS, PAIRS, strict=True):
            assert mid[a] / mid[b] == result[name]["ratio"]
        results[lane + "/" + case] = result
    write(out / "results.json", dict(cases=results, plan_sha256=digest(out / "plan.json"),
                                    observations_sha256=digest(path)))
    print(len(observed), "matched hot-loop triplets verified", flush=True)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("parent")
    cli.add_argument("trial")
    args = cli.parse_args()
    compare(args.parent, args.trial)
