"""Profile the timed Backprop loop and result-store instructions."""
from argparse import ArgumentParser
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re

from audit_shared_right_lane_products import disassemble, machine_words
from profile_backprop_regression import link, profile
from recover_workers import digest, read, write

cli = ArgumentParser(description=__doc__)
cli.add_argument("trial")
args = cli.parse_args()
s = args.trial
origins = read(Path(s + "-proof/emitted.json"))
receipt = read(Path(s + "-proof/timed.json"))["primary"]
actors = read(Path(s + "-matched/plan.json"))["actors"]["entry"]
out = Path(s + "-warm-profile")
repetitions = {"stock": 1200, "large": 600}
workers = {}
for size in repetitions:
    case = "backprop/" + size
    for role in "AB":
        workers[size, role] = actors[case][role]


def prepare(item):
    (size, role), actor = item
    folder = out / size / role
    assembly = link(actor, folder)
    timed = Path(actor["path"], actor["binary"])
    profiler = folder / "mech-entry"
    assert digest(timed) == receipt["entry/backprop/" + size][role]["binary_sha256"]
    a_start, a = machine_words(disassemble(timed))
    b_start, b = machine_words(disassemble(profiler))
    assert a_start == b_start == actor["entry_address"]
    proof = origins["backprop/" + size][role]
    loops = proof["regions"]
    word_map = proof["words"]
    assert all(a[int(pc)] == b[int(pc)] == word for pc, word in word_map.items())
    return (size, role), dict(folder=folder, assembly=assembly, loops=loops,
                               store_groups=proof.get("groups", ()),
                               a=a, b=b, binary_sha256=digest(profiler), address=a_start)


with ThreadPoolExecutor(max_workers=2) as pool:
    qualified = dict(pool.map(prepare, workers.items()))

results = {}
for size, repeats in repetitions.items():
    for role, period in (("A", 173), ("B", 173), ("B", 277), ("A", 277)):
        item = qualified[size, role]
        claims = profile(workers[size, role], item["folder"], item["assembly"], repeats, period)
        log = item["folder"] / f"samples-{period}.txt"
        pcs = Counter()
        count = re.compile(r"^1 (\d+) (-?\d+) ")
        for line in log.read_text().splitlines():
            if match := count.match(line):
                pcs[int(match[2])] += int(match[1])
        total = sum(pcs.values())
        assert total == sum(claims["symbols"].values())
        maps = []
        numerical = 0
        for lo, hi in item["loops"]:
            body = range(lo, hi + 4, 4)
            operations = Counter()
            for pc in body:
                operations[item["assembly"][0][pc][0]] += pcs[pc]
            samples = sum(operations.values())
            maps.append(dict(start=hex(lo), end=hex(hi), samples=samples, op_samples=operations))
            numerical += samples
        stores = [
            dict(loop=g["loop"], samples=sum(pcs[pc] for pc, _, _ in g["instructions"]),
                 opcodes={str(pc): count for pc, _, _ in g["instructions"] if (count := pcs[pc])})
            for g in item["store_groups"]
        ]
        # Also check the tail setup observed in this profile against the
        # identical machine words in the corresponding timed worker.
        matched_root_words = sum(
            item["a"].get(pc) == item["b"].get(pc) for pc in pcs if pc in item["a"] and pc in item["b"]
        )
        results[f"{size}/{role}/{period}"] = dict(
            repeats=repeats, overall_entry_samples=total, ordered_dot_samples=numerical,
            ordered_dot_share=numerical/total, dot_loops=maps,
            result_stores=stores, result_store_samples=sum(g["samples"] for g in stores),
            root_point_samples=claims["symbols"].get("entry", 0),
            sampled_exact_root_words=matched_root_words, raw_samples_sha256=digest(log),
            timed_actor_sha256=workers[size, role]["binary_sha256"],
            profile_binary_sha256=item["binary_sha256"], entry_address=hex(item["address"]),
        )
        print(size, role, period, total, numerical, f"{numerical/total:.2%}",
              "result store sites", sum(g["samples"] for g in stores), flush=True)
write(out / "attribution.json", results)
