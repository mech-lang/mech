"""Pool two independent confirmations of identical actors per case and boundary."""
from math import prod
from random import Random
from statistics import median
from common import *

group=sys.argv[1]
cases=GROUPS[group]
campaigns=(group,group+"-recheck", "shared-product-column-admission", "shared-product-column-admission-recheck")
results={}
for lane in ("whole","entry"):
    captures=[]
    for study in campaigns:
        root=HERE if study.startswith(group) else SCRATCH/"shared-product-column-admission"
        path=root/"studies"/study/("confirm-"+lane)/"observations.jsonl"
        by_case={case:[{} for _ in range(24)] for case in cases}
        actors={}
        for line in path.read_text().splitlines():
            event=json.loads(line)
            role,case,at=event["actor"],event["case"],event["block"]
            if case not in by_case:
                continue
            assert role not in by_case[case][at]
            by_case[case][at][role]=event["seconds"]
            assert actors.setdefault((case,role),event["binary_sha256"])==event["binary_sha256"]
        assert all(set(row)==set("ABC") for blocks in by_case.values() for row in blocks)
        if captures:
            assert captures[0]["actors"]==actors
        captures.append({"cases":by_case,"actors":actors,"observations_sha256":sha(path)})
    by_case={}
    draws={}
    for case in cases:
        point=[{r:median(row[r] for row in record["cases"][case]) for r in "ABC"} for record in captures]
        prev=prod(row["A"]/row["C"] for row in point) ** (1/len(point))
        curr=prod(row["B"]/row["C"] for row in point) ** (1/len(point))
        rng=Random(group+":"+lane+":"+case)
        def sample():
            ratios=[]
            for record in captures:
                blocks=record["cases"][case]
                picked=[blocks[start+rng.randrange(6)] for start in range(0,24,6) for _ in range(6)]
                ratios.append(median(row["A"] for row in picked)/median(row["B"] for row in picked))
            return prod(ratios) ** (1/len(ratios))
        draws[case]=[sample() for _ in range(20000)]
        ordered=sorted(draws[case])
        by_case[case]={"previous_ratio":prev,"new_ratio":curr,"speedup_percent":100*(prev/curr-1),
                       "interval95_percent":[100*(ordered[k]-1) for k in (499,19499)]}
    agg=sorted(prod(sample) ** (1 / len(cases)) for sample in zip(*(draws[case] for case in cases)))
    prev=prod(row["previous_ratio"] for row in by_case.values()) ** (1 / len(cases))
    curr=prod(row["new_ratio"] for row in by_case.values()) ** (1 / len(cases))
    by_case["geomean"]={"previous_ratio":prev,"new_ratio":curr,"speedup_percent":100*(prev/curr-1),
                        "interval95_percent":[100*(agg[k]-1) for k in (499,19499)]}
    results[lane]={"cases":by_case,"campaigns":campaigns,
                   "observation_sha256":[r["observations_sha256"] for r in captures]}
write(HERE/(group+"-four-confirmations.json"),results)
for lane,rec in results.items():
    for name,r in rec["cases"].items():
        print(lane,name,f"{r['previous_ratio']:.3f} to {r['new_ratio']:.3f} ({r['speedup_percent']:+.2f}%)",
              [round(x,2) for x in r["interval95_percent"]])
