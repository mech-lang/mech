from common import *
from math import prod
from random import Random
from statistics import median

campaigns = ("private-bank-map-placement", "private-bank-map-placement-recheck")
result = {}
for lane in ("whole", "entry"):
    records = []
    point = []
    for name in campaigns:
        folder = HERE/"studies"/name/("confirm-"+lane)
        rows = [json.loads(s) for s in (folder/"observations.jsonl").read_text().splitlines()]
        triples = [dict() for _ in range(24)]
        actors = {}
        for item in rows:
            assert item["case"]=="gramschmidt"
            role=item["actor"]
            assert role not in triples[item["block"]]
            triples[item["block"]][role]=item["seconds"]
            assert actors.setdefault(role,item["binary_sha256"])==item["binary_sha256"]
        assert all(set(block)==set("ABC") for block in triples)
        if records: assert records[0]["actors"]==actors
        by_role={r:median(x[r] for x in triples) for r in "ABC"}
        point.append((by_role["A"]/by_role["C"],by_role["B"]/by_role["C"]))
        records.append({"triples":triples,"actors":actors,"observations":sha(folder/"observations.jsonl")})
    r=Random("gramschmidt-private-map-two-confirmations-"+lane)
    draws=[]
    for i in range(20000):
        per_campaign=[]
        for record in records:
            selected=[record["triples"][start+r.randrange(6)] for start in range(0,24,6) for _ in range(6)]
            per_campaign.append(median(row["A"] for row in selected)/median(row["B"] for row in selected))
        draws.append(prod(per_campaign)**.5)
    draws.sort()
    prev=prod(a for a,b in point)**.5
    curr=prod(b for a,b in point)**.5
    result[lane]={"previous_ratio":prev,"new_ratio":curr,"speedup_percent":100*(prev/curr-1),
                 "interval_95_percent":[100*(draws[j]-1) for j in (499,19499)],
                 "campaigns":campaigns,"observation_sha256":[record["observations"] for record in records],
                 "paired_triples_in_each_campaign":24}
write(HERE/"pooled-confirmations.json",result)
for boundary,r in result.items():
    print(boundary, f"{r['previous_ratio']:.3f} to {r['new_ratio']:.3f} ({r['speedup_percent']:+.2f}%)",
        "95% interval", [round(x,2) for x in r["interval_95_percent"]])
