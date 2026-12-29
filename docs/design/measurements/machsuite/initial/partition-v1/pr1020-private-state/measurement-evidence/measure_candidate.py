"""Single fixed matched timing campaign at both established call boundaries."""
from collections import defaultdict
from itertools import permutations
from pathlib import Path
from hashlib import sha256
from random import Random
import json
import math
import subprocess
import sys

ROOT = Path(__file__).resolve().parent
OLD = Path("./scratch/holdout")
NEW = Path("./scratch/rest")
HISTORY = Path("./scratch/history")
MATH = Path("./scratch/libm")
sys.path[:0] = [str(OLD), str(NEW), str(HISTORY)]
from measure import BLOCKS, SEED, run, sample as sample_entry
from remaining_measure import summarize
from prepare_c import C_FLAGS, CLANG

LANES = ("entry", "whole")
ROLES = ("A", "B", "C")

def load(path):
    return json.loads(path.read_bytes())

def digest(path):
    return sha256(path.read_bytes()).hexdigest()

def c_actor(name, lane):
    if name in ("backprop", "fft-transpose"):
        config = load(MATH / "qualification.json")[name]["C"]
        folder = Path(config["directory"])
        binary = "c-worker"
        method = lane
    elif name in load(OLD / "c-qualification.json"):
        if lane == "entry":
            config = load(OLD / "c-qualification.json")[name]
            folder = OLD / "cases" / name
            binary = "c-entry"
            method = "old_entry"
        else:
            config = load(HISTORY / "complete/qualification.json")[name]["C"]
            folder = HISTORY / "complete/C" / name
            binary = "c-whole"
            method = "sample"
    else:
        config = load(NEW / "c-qualification.json")[name]
        folder = NEW / "cases" / name
        binary = "c-worker"
        method = lane
    binary_hash = digest(folder / binary)
    if "binary_sha256" in config:
        assert binary_hash == config["binary_sha256"], (name, lane)
    return dict(folder=str(folder), binary=binary, method=method, arguments=config["arguments"], binary_sha256=binary_hash)

def mech_actor(folder, lane):
    qualified = load(folder / "qualification.json")["original"]
    folder = folder / "original"
    actor = dict(folder=str(folder), binary="mech-" + lane, **qualified["qualified"][lane])
    assert digest(folder / actor["binary"]) == actor["binary_sha256"]
    assert digest(folder / "entry.o") == qualified["object_sha256"]
    return actor

def measure_one(role, actor, expected):
    folder = Path(actor["folder"])
    if role == "C":
        if actor["method"] == "old_entry":
            return sample_entry(folder, actor, "C", expected)
        result = run(["./" + actor["binary"], actor["method"], *actor["arguments"]], folder)
        warm, actual = map(json.loads, result.splitlines())
        assert warm["elapsed_ns"] == 0 and warm["values"] == actual["values"] == expected
        duration = float(actual["elapsed_ns"])
    else:
        result = run(["./" + actor["binary"], "sample"], folder)
        fields = result.splitlines()
        assert [l for l in fields if l.startswith("call ")] == ["call warm 0 0", "call actual 0 0"]
        words = [l.split()[1] for l in fields if l.startswith("word ")]
        count = len(expected)
        assert len(words) == 2*count
        for form in (words[:count], words[count:]):
            assert sha256(bytes.fromhex("".join(form))).hexdigest() == actor["output_sha256"]
        seconds, = [l.split()[1] for l in fields if l.startswith("sample ")]
        duration = float(seconds) * 1e9
    assert math.isfinite(duration) and duration > 0
    return duration

def measure(part, candidate):
    cases = load(ROOT / ("qualification-" + part + ".json"))
    names = [record["case"] for record in cases.values()]
    baseline = Path("./scratch/partition") / "cases"
    boxes = {
        name: {
            lane: {"A": mech_actor(baseline / name, lane), "B": mech_actor(ROOT / "qualified" / name, lane),
                   "C": c_actor(name, lane)}
            for lane in LANES
        }
        for name in names
    }
    expected = {name: load(baseline / name / "typed-fixture.json")["expected"] for name in names}
    pairings = [(lane, name) for lane in LANES for name in names]
    seed = SEED + (1641 if part == "optimization" else 1642)
    rng = Random(seed)
    orders = {}
    for group in pairings:
        orders[group] = ["".join(order) for order in permutations(ROLES)] * (BLOCKS//6)
        rng.shuffle(orders[group])
    schedule = []
    for i in range(BLOCKS):
        pairs = pairings.copy()
        rng.shuffle(pairs)
        schedule.append([(lane, name, orders[(lane, name)][i]) for lane, name in pairs])
    dest = ROOT / ("measurement-" + part)
    dest.mkdir()
    plan = {
        "baseline": "f7283193cdae81db373b823850248a18553a6c6c",
        "candidate": candidate,
        "candidate_driver_sha256": digest(ROOT / "candidate-driver"),
        "clang": subprocess.check_output([CLANG, "--version"],text=True).splitlines()[0],
        "clang_flags": C_FLAGS,
        "blocks": BLOCKS, "seed": seed, "partition": part, "schedule": schedule, "actors": boxes,
        "boundaries": {
            "entry": "Prepared inputs, heap and output slots. One compiled entry invocation.",
            "whole": "Caller inputs ready through binding, allocation, invocation and reclamation. Validation excluded on both sides.",
        },
    }
    (dest / "plan.json").write_text(json.dumps(plan, indent=2)+"\n")
    data = defaultdict(list)
    with (dest/"observations.jsonl").open("x") as log:
        for index, scheduled in enumerate(schedule):
            for lane, name, order in scheduled:
                values = {role: measure_one(role, boxes[name][lane][role], expected[name]) for role in order}
                data[lane,name].append(values)
                print(json.dumps(dict(block=index,boundary=lane,case=name,order=order,duration_ns=values)),file=log,flush=True)
            if (index+1)%12 == 0:
                print(f"{index+1}/{BLOCKS} matched blocks, every output validated",flush=True)
    results = summarize(data, names)
    (dest / "results.json").write_text(json.dumps(
        dict(baseline=plan["baseline"],candidate=candidate,blocks=BLOCKS,partition=part,
             measures=results, plan_sha256=digest(dest/"plan.json"),
             observations_sha256=digest(dest/"observations.jsonl")), indent=2)+"\n")
    for lane, metrics in results.items():
        print(lane,metrics["geometric_mean"],flush=True)

if __name__ == "__main__":
    measure(*sys.argv[1:])
