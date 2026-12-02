"""One predeclared, balanced A/A/C comparison of the historical 2mm executable."""
import argparse
import hashlib
import itertools
import json
import math
import os
from pathlib import Path
import random
import statistics
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "hosts/gpu/tests/fixtures/polybench"
sha = lambda data: hashlib.sha256(data).hexdigest()


def load(path):
    return json.loads(path.read_text())


def save_new(path, value):
    with path.open("x") as output:
        print(json.dumps(value, indent=2, allow_nan=False), file=output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", choices=("plan", "run"))
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--mech", type=Path, required=True)
    parser.add_argument("--strict-c", type=Path, required=True)
    args = parser.parse_args()
    out, mech, strict_c = args.out.resolve(), args.mech.resolve(), args.strict_c.resolve()
    out.mkdir(parents=True, exist_ok=True)
    actors = {"A": mech, "B": mech, "C": strict_c}
    hashes = {name: sha(path.read_bytes()) for name, path in actors.items()}
    case = next(c for c in load(FIXTURE / "cases.json")["cases"] if c["name"] == "2mm")
    assert hashes["C"] == load(FIXTURE / "baseline-m3-mini.json")["runs"]["2mm-mini"]["c_binary_sha256"]
    if args.stage == "plan":
        rng = random.Random(2026120201)
        orders = ["".join(p) for p in itertools.permutations("ABC")]
        schedule = [order for _ in range(4) for order in rng.sample(orders, len(orders))]
        save_new(out / "plan.json", {
            "program": "2mm", "lane": "historical compact-owned whole call",
            "diagnostic": "One comparison of the identical worker in both Mech positions. No holdout observations.",
            "entry": "mech_compact_closed_v2", "source_sha256": case["mech_sha256"],
            "cache": "one warm call, then the original 33556480-byte cache traversal in each fresh process",
            "sha256": hashes, "schedule": schedule, "analysis": "ratio of medians, 95% epoch-stratified block bootstrap",
            "variation": "Report ratios by position and epoch; flag a material separation if the A/B 95% interval excludes 1 and the point differs by more than 5%.",
        })
        return
    plan = load(out / "plan.json")
    assert plan["sha256"] == hashes and hashes["A"] == hashes["B"]
    assert len(plan["schedule"]) == 24
    def environment():
        thermal = subprocess.run(["pmset","-g","therm"], capture_output=True, text=True)
        return {"load": os.getloadavg(), "thermal_status": thermal.returncode,
                "thermal": (thermal.stdout + thermal.stderr).strip(), "unix_seconds": time.time()}
    before = environment()
    observations = []
    env = {k:v for k,v in os.environ.items() if not k.startswith(("MECH_", "DYLD_", "LD_"))}
    with (out / "observations.jsonl").open("x") as stream:
        for block, order in enumerate(plan["schedule"]):
            for position, name in enumerate(order):
                run = subprocess.run([actors[name], "1"], capture_output=True, env=env, check=True)
                stdout = run.stdout.splitlines()
                if name == "C":
                    record = json.loads(stdout[-1])
                    (seconds,) = record["samples_seconds"]
                    assert len(record["values"]) == len(case["expected"])
                    assert all(math.isclose(v,x,rel_tol=1e-10,abs_tol=1e-9) for v,x in zip(record["values"],case["expected"]))
                else:
                    assert run.stdout[:run.stdout.rfind(b"SAMPLE ")] == (mech.parent / "result.stdout").read_bytes()
                    tag, token = stdout[-1].split()
                    assert tag == b"SAMPLE"
                    seconds = float(token)
                assert math.isfinite(seconds) and seconds > 0
                row = {"block":block,"position":position,"order":order,"actor":name,"seconds":seconds,
                       "load":os.getloadavg(),"unix_seconds":time.time(),"stdout_sha256":sha(run.stdout)}
                observations.append(row)
                print(json.dumps(row),file=stream,flush=True)
    after = environment()
    times = {name:[o["seconds"] for o in observations if o["actor"]==name] for name in actors}
    def ratio(blocks, left, right):
        return statistics.median(times[left][i] for i in blocks) / statistics.median(times[right][i] for i in blocks)
    rng = random.Random(2026120202)
    draws = sorted(ratio([i*6+rng.randrange(6) for i in range(4) for _ in range(6)],"A","B") for _ in range(10000))
    interval = [draws[250],draws[9749]]
    point = ratio(range(24),"A","B")
    by_position = {}
    for pos in range(3):
        med = {a:statistics.median(r["seconds"] for r in observations if r["actor"]==a and r["position"]==pos) for a in actors}
        by_position[str(pos)] = {a+"/C":med[a]/med["C"] for a in "AB"}
    save_new(out/"result.json", {"plan_sha256":sha((out/"plan.json").read_bytes()),
        "raw_sha256":sha((out/"observations.jsonl").read_bytes()), "before":before,"after":after,
        "A/C":ratio(range(24),"A","C"),"B/C":ratio(range(24),"B","C"),"A/B":point,"interval95":interval,
        "material":abs(point-1)>0.05 and (interval[0]>1 or interval[1]<1),
        "by_position":by_position, "by_epoch":[{a+"/C":ratio(range(i*6,i*6+6),a,"C") for a in "AB"} for i in range(4)]})


if __name__ == "__main__":
    main()
