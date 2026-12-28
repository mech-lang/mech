import subprocess
from common import *

name="centered-variance-normalization"
plan=read(HERE/"studies"/name/"plan.json")
case=next(row for row in read(FIXTURE/"cases.json")["cases"] if row["name"]=="correlation")
rows,columns=case["inputs"]["data"]["shape"]
centers=rows*columns
forms={}
for form in ("original","decoded"):
    roles={}
    for role in "AB":
        arm=read(valid(plan["arms"][role]))
        obj=valid(arm["inventory"]["cases"]["correlation"][form]["object"])
        meta=read(obj.with_suffix(".metadata.json"))
        groups=meta["fused_ordered_sums"]
        [lead]=[g for g in groups if g.get("consumer_broadcast")]
        [variance]=[g for g in groups if "scalar_map_broadcast" in g]
        scale=variance["scalar_map_broadcast"]["store"]
        allocation=lead["operations"][-1]
        normalize=variance["exit"]
        fusion=lead.get("centered_variance")
        if role=="B":
            assert fusion is not None
            assert fusion["variance_operations"]==variance["operations"]
            assert (fusion["scale_store"],fusion["normalize"])==(scale,normalize)
        else:
            assert fusion is None
        work=read(HERE/f"{role}-work.json")["correlation/"+form]
        assert work["objects"]["scored"]==sha(obj)
        assert work["full_liveout_transcript_matches"]
        assert len(set(work["run"]["storage"]))==1
        storage=list(map(int,work["run"]["storage"][0].split()[1:]))
        assert storage==([3,8*(centers+columns*columns+columns),0,0,8*(centers+columns*columns)]
                        if role=="A" else [2,8*(centers+columns*columns),0,0,8*(centers+columns*columns)])
        ledger={line.split(" ",3)[2]:line.split(" ",3)[3]
                for line in work["trace"] if line.startswith("source-work actual ")}
        assert f"materialized_cells: {centers}," in ledger[f"Some({allocation})"]
        assert f"materialized_cells: {centers}," in ledger[f"Some({normalize})"]
        removed=f"Some({scale})"
        if role=="A":
            assert f"requested_bytes: {8*columns}," in ledger[removed]
        else:
            assert removed not in ledger
        asm=subprocess.check_output(["otool","-tvV","-p","_mech_compact_closed_v2",obj],text=True)
        (HERE/f"{role}-{form}.asm").write_text(asm)
        roles[role]={"object_sha256":sha(obj),"centering":allocation,"normalize":normalize,
                     "code_bytes":meta["code_bytes"],"stack_bytes":meta["stack_bytes"],
                     "proof":fusion,"storage":storage,
                     "assembly_sha256":sha(HERE/f"{role}-{form}.asm")}
    forms[form]=roles
edge=HERE/"edge/B-selected/receipt.json"
checks=read(edge)
passes=sum(sum(p["calls"] for p in item["passes"].values()) for item in checks.values())
assert passes==312
evidence={"forms":forms,"variance_reads_removed":centers,"variance_read_bytes_removed":8*centers,
          "coefficient_cells_removed":columns,"coefficient_payload_bytes_removed":8*columns,
          "source_work_receipts":{role:sha(HERE/f"{role}-work.json") for role in "AB"},
          "edge_calls":passes,"edge_receipt":sha(edge)}
write(HERE/"physical.json",evidence)
print(f"Both forms omit {centers} centered-cell reads and one {8*columns}-byte scale allocation.")
