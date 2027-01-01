from common import *
import re

name="scalar-reflected-division"
plan=read(HERE/"studies"/name/"plan.json")
case=next(case for case in read(FIXTURE/"cases.json")["cases"] if case["name"]=="durbin")
last=case["inputs"]["n"]["u64"]
pivots=list(range(2,last+1))
pairs=sum((k-1)//2 for k in pivots)
groups=sum((k-1)//4 for k in pivots)
remaining=sum(((k-1)>>1)&1 for k in pivots)
centers=sum(not (k&1) for k in pivots)
cells=2*pairs+len(pivots)+centers
assert pairs==2*groups+remaining

measured={}
for form in ("original","decoded"):
    measured[form]={}
    traces={}
    for role in "AB":
        obj=valid(read(valid(plan["arms"][role]))["inventory"]["cases"]["durbin"][form]["object"])
        meta=read(obj.with_suffix(".metadata.json"))
        [phase]=meta["numeric_phases"]
        symbol=phase["symbol"]
        assembly=subprocess.check_output(["otool","-tvV","-p","_"+symbol,obj],text=True)
        opcodes={}
        addresses=[]
        start=None
        for line in assembly.splitlines():
            found=re.match(r"^([0-9a-f]+)\t([^\t]+)(?:\t.*)?$",line)
            if not found:continue
            at,op=found.groups()
            at=int(at,16)
            if start is None:start=at
            if at>=start+phase["code_bytes"]:break
            opcodes[op]=opcodes.get(op,0)+1
            if op=="fdiv":addresses.append(f"{at:x}")
        assert opcodes.get("fdiv")== (4 if role=="A" else 1)
        assert opcodes.get("fmul.2d")==1
        trace=read(HERE/f"{role}-work.json")["durbin/"+form]
        assert trace["objects"]["scored"]==sha(obj) and trace["full_liveout_transcript_matches"]
        assert any(f"materialized_cells: {cells}," in line and line.startswith("source-work actual ")
                   for line in trace["trace"])
        traces[role]=trace["trace"]
        measured[form][role]={"object_sha256":sha(obj),"phase_code_bytes":phase["code_bytes"],
            "phase_stack_bytes":phase["stack_bytes"],"phase_division_addresses":addresses}
        if form=="original":
            (HERE/f"{role}-phase.asm").write_text(assembly)
    assert traces["A"]==traces["B"]
assert measured["original"]==measured["decoded"]
receipt=HERE/"edge-B/receipt.json"
calls=sum(policy["calls"] for rec in read(receipt).values() for policy in rec["results"].values())
assert calls==276
old=pairs+centers+len(pivots)
write(HERE/"physical.json",{"forms":measured,"pivots":len(pivots),"scalar_pair_iterations_before":pairs,
    "scalar_pair_iterations_after":pairs,"cell_stores":cells,
    "centers":centers,"coefficient_divisions_before":old,"coefficient_divisions_after":len(pivots),
    "eliminated_coefficient_divisions":old-len(pivots),"identical_source_work_ledger":True,
    "linked_checks":calls,"edge_receipt_sha256":sha(receipt)})
print(f"The reached {len(pivots)} pivots omit {old-len(pivots)} divisions while retaining the existing pair traversal.")
