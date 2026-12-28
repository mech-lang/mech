"""Diagnostic crossover using both exact production workers and marked copies."""
from itertools import permutations
from pathlib import Path
from random import Random
from statistics import median
import json
import runpy
import subprocess

here = Path(__file__).resolve().parent
baseline = runpy.run_path(str(here.parent/"mvt-selected-complete-profile/run.py"))
trial = runpy.run_path(str(here/"run.py"))
study = json.loads(trial["planfile"].read_bytes())
ports = {
    role: trial["fingerprint"](actor)
    for role, actor in study["actors"]["whole"]["mvt"].items()
}
for role, helper in (("A",baseline),("B",trial)):
    root = helper["HERE"]/"probe"
    assert trial["digest"](root/"entry.o") == trial["digest"](ports[role].parent/"entry.o")
    ports[role+"-tags"] = root/"marked"

expected = {}
for role, path in ports.items():
    args = ("check",) if role == "C" else ("whole","check")
    sample = subprocess.run([path,*args],capture_output=True,text=True,check=True)
    expected[role] = trial["cells"](sample.stdout)
assert expected["A"] == expected["B"] == expected["A-tags"] == expected["B-tags"]
hashes = {role:trial["digest"](path) for role,path in ports.items()}
trial["write"](here/"crossover-actors.json",hashes)
rng = Random("mvt-shared-product-status-free-replay")
orders = list(permutations(ports))
rng.shuffle(orders)
observations=[]
with (here/"crossover.jsonl").open("x") as log:
    for index, order in enumerate(orders):
        values={}
        for role in order:
            kind = "marked" if role.endswith("-tags") else role
            values[role]=trial["execute"](ports[role],kind,expected[role])
        observations.append(values)
        print(json.dumps({"block": index, "sequence": order, "data": values}),file=log,flush=True)

def estimate(rows):
    def middle(role,key):
        return median(row[role][key] for row in rows)
    c=middle("C","total")
    answer={}
    for name, key, a, b in (
        ("complete","total","A","B"),
        *((part,part,"A-tags","B-tags") for part in (
            "binding","admission","allocation","numerical","publication","cleanup"
        )),
    ):
        answer[name]=(middle(a,key)/c,middle(b,key)/c,(middle(a,key)-middle(b,key))/c)
    return answer

center=estimate(observations)
draws=[estimate(rng.choices(observations,k=len(observations))) for _ in range(4000)]
summary = {
    name: {"before_over_C": a, "after_over_C": b, "saved_share_of_C": gain,
           "paired95_share_of_C":[sorted(draw[name][2] for draw in draws)[i] for i in (99,3899)]}
    for name,(a,b,gain) in center.items()
}
trial["write"](here/"crossover-summary.json",summary)
print(json.dumps(summary,indent=2))
