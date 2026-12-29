"""Verify the numerical words and first selection loop loads of all paired placements."""
from pathlib import Path
from collections import defaultdict
import sys,json
from recover_workers import read,digest,write
from audit_shared_right_lane_products import verify_ratios
from audit_typed_fold_literals import check_root_region as checked_leaf

[stem]=sys.argv[1:]
proof=Path(stem+"-proof")
facts=read(proof/"emitted.json")
primary=Path(stem+"-matched")
main=read(primary/"plan.json")
root=Path(stem+"-aligned-arithmetic")
plan=read(root/"plan.json")
summary=read(root/"results.json")
rows_path=root/"observations.jsonl"
assert summary['plan_sha256']==digest(root/"plan.json")
assert summary['observation_sha256']==digest(rows_path)
assert plan["primary_plan_sha256"]==digest(primary/"plan.json")
seen=defaultdict(list)
records=[json.loads(row) for row in rows_path.read_text().splitlines()]
req=[(i,*entry) for i,block in enumerate(plan["schedule"]) for entry in block]
assert len(records)==len(req)==96*len(facts)
for item,(block,lane,case,order) in zip(records,req,strict=True):
    assert (item["block"],item["lane"],item["case"],item["order"])==(block,lane,case,order)
    assert list(item["time_ns"])==list(order)
    seen[lane,case].append(item["time_ns"])
audited={}
for (lane,case),samples in seen.items():
    key=lane+"/"+case
    verify_ratios(samples,summary["cases"][key])
    anchor=plan["workers"][key]
    actors=anchor["actors"]
    assert actors["C"]==main["actors"][lane][case]["C"]
    row={}
    for role,actor in actors.items():
        binary=Path(actor["path"])/actor["binary"]
        assert digest(binary)==actor["binary_sha256"]
        if role=="C": continue
        obj=facts[case]["objects"]["A"] if role=="A" else anchor["alignment_only_object_sha256"]
        assert digest(binary.parent/"entry.o")==obj
        base,words=checked_leaf(binary,facts[case],role)
        pc=base+facts[case]["arithmetic"][role]["first"]
        assert pc==int(anchor["address"],16)
        row[role]={"first_selection":hex(pc),"leaf":hex(base),"verified_words":len(words),"worker":actor["binary_sha256"]}
    audited[key]=row
write(proof/"alignment.json",audited)
print(len(records),"aligned triplets independently verified")
