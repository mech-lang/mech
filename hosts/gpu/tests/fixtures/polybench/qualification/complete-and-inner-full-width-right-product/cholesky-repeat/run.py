"""Repeat one matched complete-call case whose A and B executables are byte identical."""
import hashlib
from itertools import permutations
import json
from pathlib import Path
import random
import runpy
from statistics import median
import subprocess

here=Path(__file__).resolve().parent
plan=json.loads((here/"assembled/plan.json").read_bytes())
selected=plan["actors"]["whole"]["cholesky"]
assert selected["A"]["sha256"]==selected["B"]["sha256"]
assert selected["A"]["expected"]==selected["B"]["expected"]
validate=runpy.run_path(plan["sources"]["validation"]["path"])["validation"]
argv={role:selected["C" if role=="C" else "B"]["argv"] for role in "ABC"}
for role in argv:
    with open(argv[role][0],"rb") as stream:
        assert hashlib.file_digest(stream,"sha256").hexdigest()==selected[role]["sha256"]

root=here/"cholesky-repeat"
root.mkdir()
rng=random.Random(400123)
orders=list(permutations("ABC"))
schedule=[order for _ in range(8) for order in rng.sample(orders,6)]
locked={"purpose":"unchanged Cholesky complete-call crossover", "actors":selected,
        "plan_sha256":hashlib.sha256((here/"assembled/plan.json").read_bytes()).hexdigest(),
        "schedule":schedule,"same_mech_executable_path":argv["A"]==argv["B"]}
(root/"plan.json").write_text(json.dumps(locked,indent=2)+"\n")
samples=[]
with (root/"observations.jsonl").open("x") as out:
    for block,order in enumerate(schedule):
        row={}
        for role in order:
            result=subprocess.check_output(argv[role])
            expected=selected[role]["expected"]
            actual=validate(result.decode(),expected["cells"],True)["actual"]
            assert all(actual[key]==val for key,val in expected.items()),role
            row[role]=actual["seconds"]
            record={"block":block,"role":role,"seconds":row[role],"liveout":actual["liveout_sha256"],
                    "stdout_sha256":hashlib.sha256(result).hexdigest()}
            out.write(json.dumps(record)+"\n")
        samples.append(row)
        out.flush()

def measures(rows):
    c=median(row["C"] for row in rows)
    return {"A":median(row["A"] for row in rows)/c,"B":median(row["B"] for row in rows)/c,
            "combined":median(row[role] for row in rows for role in "AB")/c}
est=measures(samples)
replicates=[]
for _ in range(20000):
    drawn=[samples[epoch+rng.randrange(6)] for epoch in range(0,48,6) for _ in range(6)]
    replicates.append(measures(drawn)["combined"])
replicates.sort()
receipt={"matched_triples":len(schedule),"mech_c":est,
         "combined_interval95":[replicates[499],replicates[19499]],
         "observations_sha256":hashlib.sha256((root/"observations.jsonl").read_bytes()).hexdigest()}
(root/"result.json").write_text(json.dumps(receipt,indent=2)+"\n")
print(json.dumps(receipt),flush=True)
