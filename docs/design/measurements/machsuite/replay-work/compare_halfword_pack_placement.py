"""Re-run the same machine words at matching internal loop addresses."""
from argparse import ArgumentParser
from collections import defaultdict
from itertools import permutations
from pathlib import Path
from random import Random
import json

from align_macho_text import relink_source
from audit_deinterleaved_halfword_packs import disassemble, live_words
from audit_shared_right_lane_products import verify_ratios
from check_sparse_placement import PAGE, worker
from recover_workers import digest, expected, read, write
from time_recovered_matrix import measures, sample


def linked_leaf(actor, fact, role):
    binary = Path(actor["path"], actor["binary"])
    assert digest(binary) == actor["binary_sha256"]
    start, words = live_words(disassemble(binary, fact["symbol"]))
    assert words == {int(pc): word for pc, word in fact["leaf_words"][role].items()}
    return start


def compare(stem, part, parent=None, center_parent=False, proof_name="emitted.json"):
    primary = Path(stem + "-matched")
    old = read(primary / "plan.json")
    measured = read(primary / "results.json")
    proof = Path(stem + "-proof", proof_name)
    out = Path(stem + "-aligned-" + part).resolve()
    out.mkdir()
    jobs = {}
    domain = {}
    for case, fact in read(proof).items():
        if part == "sparse-prefix":
            facts = fact
            fact = dict(symbol="_.Lfn6", prefix=facts["prefix"],
                        objects={role: facts[role]["object"] for role in "AB"},
                        leaf_words={role: facts[role]["words"] for role in "AB"})
        source = Path(stem + "-qualified", case, "original")
        assert digest(source / "entry.o") == fact["objects"]["B"]
        patched, sha = relink_source(source, out / case / "relink-source")
        domain[case] = expected(case)
        if part == "arithmetic":
            offsets = {role: fact["arithmetic"][role]["first"] for role in "AB"}
        elif part == "sparse-prefix":
            offsets = fact["prefix"]
        else:
            offsets = {role: fact[rows]["first"] for role, rows in (("A", "baseline"), ("B", "candidate"))}
        for lane in ("whole", "entry"):
            p = old["actors"][lane][case]
            a = p["A"]
            target = linked_leaf(a, fact, "A") + offsets["A"]
            prior = linked_leaf(p["B"], fact, "B") + offsets["B"]
            base_pad = p["B"]["entry_address"] % PAGE or PAGE
            pad = base_pad + target - prior
            if parent is not None and (center_parent or not 0 < pad <= PAGE):
                source = Path(parent + "-qualified", case, "original")
                assert digest(source / "entry.o") == fact["objects"]["A"]
                old_source, old_sha = relink_source(source, out / case / lane / "control-source")
                a = worker(old_source, "A", lane, PAGE // 2, out / case / lane / "relinked-control",
                           domain[case], old_sha)
                assert a["output_sha256"] == p["A"]["output_sha256"]
                target = linked_leaf(a, fact, "A") + offsets["A"]
                pad = base_pad + target - prior
            for attempt in range(4):
                assert 0 < pad <= PAGE and pad % 4 == 0, (case, lane, part, pad)
                b = worker(patched, "B", lane, pad, out / case / lane / str(attempt), domain[case], sha)
                assert b["output_sha256"] == p["B"]["output_sha256"]
                reached = linked_leaf(b, fact, "B") + offsets["B"]
                if reached == target:
                    break
                pad += target - reached
            else:
                raise ValueError((case, lane, "loop addresses differ"))
            assert digest(Path(p["C"]["path"], p["C"]["binary"])) == p["C"]["binary_sha256"]
            jobs[lane, case] = {"A": a, "B": b, "C": p["C"]}
            print(case, lane, part, hex(target), "verified", flush=True)

    rng = Random(5_117_807)
    orders = {key: ["".join(seq) for seq in permutations("ABC")] * 8 for key in jobs}
    for order in orders.values():
        rng.shuffle(order)
    blocks = []
    for i in range(48):
        visit = list(jobs)
        rng.shuffle(visit)
        blocks.append([(*key, orders[key][i]) for key in visit])
    write(out / "plan.json", dict(
        part=part, baseline=measured["baseline"], candidate=measured["candidate"],
        comparison_sha256=digest(primary / "results.json"), emitted_sha256=digest(proof),
        actors={lane + "/" + case: actors for (lane, case), actors in jobs.items()},
        schedule=blocks,
    ))
    path = out / "observations.jsonl"
    with path.open("x") as log:
        for i, block in enumerate(blocks):
            for lane, case, order in block:
                times = {role: sample(role, jobs[lane, case][role], lane, domain[case]) for role in order}
                print(json.dumps(dict(block=i, case=case, lane=lane, order=order, time_ns=times)),
                      file=log, flush=True)

    samples = [json.loads(line) for line in path.read_text().splitlines()]
    pairs = [(i, *visit) for i, block in enumerate(blocks) for visit in block]
    grouped = defaultdict(list)
    for pair, row in zip(pairs, samples, strict=True):
        assert pair == (row["block"], row["lane"], row["case"], row["order"])
        assert "".join(row["time_ns"]) == row["order"]
        grouped[row["lane"], row["case"]].append(row["time_ns"])
    boot = Random(5_117_808)
    draws = [boot.choices(range(48), k=48) for _ in range(10_000)]
    values = {}
    for (lane, case), rows in grouped.items():
        result = measures(rows, draws)
        verify_ratios(rows, result)
        values[lane + "/" + case] = result
    write(out / "results.json", dict(
        cases=values, plan_sha256=digest(out / "plan.json"),
        observation_sha256=digest(path),
    ))
    print(len(samples), "verified loop-aligned triplets", flush=True)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--part", choices=("arithmetic", "packing", "sparse-prefix"), required=True)
    parser.add_argument("--parent")
    parser.add_argument("--center-parent", action="store_true")
    args = parser.parse_args()
    compare(args.stem, args.part, args.parent, args.center_parent)
