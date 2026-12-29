"""Cross the same two compiler builds with their existing timed link placements."""
from collections import defaultdict
from itertools import permutations
from pathlib import Path
from random import Random
from statistics import median
import json

from recover_workers import digest, expected, read, write
from time_recovered_matrix import sample

stem = "sparse-row-continuations"
out = Path(stem + "-placement-crossover")
out.mkdir()
main = Path(stem + "-matched")
primary = read(main / "plan.json")
cases = (("whole", "spmv/stock"), ("entry", "spmv/large"))
actors, fixtures = {}, {}
for lane, case in cases:
    place = read(Path(stem + "-placement-" + case.replace("/","-"), "plan.json"))
    assert place["diagnostic_of_sha256"] == digest(main/"results.json")
    initial = primary["actors"][lane][case]
    fixed = place["actors"][lane+"/2e00"]
    job = lane + "/" + case
    fixtures[job] = expected(case)
    actors[job] = dict(
        ap=initial["A"], bp=initial["B"], af=fixed["A"], bf=fixed["B"],
    )
    for left,right in (("ap","af"),("bp","bf")):
        one,two=(actors[job][name] for name in (left,right))
        assert one["object_sha256"] == two["object_sha256"]
        assert one["output_sha256"] == two["output_sha256"]
        assert one["binary_sha256"] != two["binary_sha256"]
    for view in actors[job].values():
        assert digest(Path(view["path"],view["binary"])) == view["binary_sha256"]

rng = Random(12122026)
orders = {job: list(permutations(arms))*2 for job,arms in actors.items()}
for order in orders.values():
    rng.shuffle(order)
schedule = []
for block in range(48):
    jobs = list(actors)
    rng.shuffle(jobs)
    schedule += [(block,j,orders[j][block]) for j in jobs]
write(out/"plan.json",dict(schedule=schedule,actors=actors,primary_sha256=digest(main/"plan.json")))
obs = defaultdict(list)
with (out/"observations.jsonl").open("x") as f:
    for block,job,order in schedule:
        lane,case=job.split("/",1)
        values = {arm:sample(arm[0].upper(),actors[job][arm],lane,fixtures[job]) for arm in order}
        print(json.dumps(dict(block=block,job=job,order=order,time_ns=values)),file=f,flush=True)
        obs[job].append(values)
rng = Random(12122027)
draws = [rng.choices(range(48),k=48) for _ in range(10000)]
comparisons = {
    "candidate_at_primary": ("ap","bp"),
    "candidate_at_fixed": ("af","bf"),
    "move_baseline_to_fixed": ("ap","af"),
    "move_candidate_to_fixed": ("bp","bf"),
}
results={}
for job,rows in obs.items():
    assert len(rows) == 48
    results[job]={}
    for name,(first,second) in comparisons.items():
        def speedup(indices):
            return median(rows[i][first] for i in indices)/median(rows[i][second] for i in indices)
        intervals=sorted(speedup(indices) for indices in draws)
        r = speedup(range(48))
        bounds = [intervals[250],intervals[9749]]
        results[job][name]=dict(ratio=r,ci95=bounds)
        print(job,name,*(f"{(v-1)*100:+.2f}%" for v in (r,*bounds)),flush=True)
write(out/"results.json",dict(results=results,plan_sha256=digest(out/"plan.json"),
                              observation_sha256=digest(out/"observations.jsonl")))
