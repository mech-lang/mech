import re
from common import *

directory=HERE/"durbin"
form_receipts={}
phase_row=re.compile(r"source-work actual Some\(4\) Row \{.* phase_calls: 1,")
for arm, path in (("A",BASE),("B",directory/"training/arm/arm.json")):
    actor=read(path)
    obs=read(directory/(arm+"-work.json"))
    qualification=read(valid(actor["entry_qualification"]))
    form_receipts[arm]={}
    for form in ("original","decoded"):
        obj=valid(actor["inventory"]["cases"]["durbin"][form]["object"])
        meta=read(obj.with_suffix(".metadata.json"))
        [phase]=meta["numeric_phases"]
        assert phase["header"]==4 and len(phase["ordered_folds"])==1
        assert phase["ordered_folds"][0]["site"]==32 and phase["reflected_maps"][0]["bank_elements"]==40
        assert phase.get("opposing_vector_folds")==([32] if arm=="B" else None)
        asm=subprocess.check_output(["otool","-tvV","-p","_mech_compact_numeric_4",obj],text=True)
        rest=asm[asm.index("_mech_compact_numeric_4:\n"):].splitlines()
        instructions=[line for line in rest[1:] if re.match(r"^[0-9a-f]{16}\t",line)]
        start=int(instructions[0].split()[0],16)
        fast=[rest[0],*[line for line in instructions
                        if start <= int(line.split()[0],16) < start+phase["code_bytes"]]]
        (directory/f"{arm}-{form}.phase.asm").write_text("\n".join(fast)+"\n")
        packed=[i for i,line in enumerate(fast) if "fmul.2d" in line]
        exchange=[i for i,line in enumerate(fast) if "ext.16b" in line]
        assert len(packed)==len(exchange)==(1 if arm=="B" else 0)
        schedule=[]
        if arm=="B":
            at=packed[0]
            schedule=fast[at-7:at+8]
            assert any("ldur\tq" in line and "-0x8" in line for line in schedule)
            assert "ext.16b" in fast[at-1]
            assert "fadd\t" in fast[at+1] and "fadd\t" in fast[at+3]
        run=obs["durbin/"+form]
        assert run["full_liveout_transcript_matches"] and run["objects"]["scored"]==sha(obj)
        assert sum(bool(phase_row.match(line)) for line in run["trace"])==1
        storage=qualification["cases"]["durbin"][form]["calls"]["actual"]["storage"]
        assert storage["requests"]==1 and storage["requested_bytes"]==320
        form_receipts[arm][form]={
            "object_sha256":sha(obj),"instrumented_object_sha256":run["objects"]["observed"],
            "phase_code_bytes":phase["code_bytes"],"phase_stack_bytes":phase["stack_bytes"],
            "entry_code_bytes":meta["code_bytes"],"entry_stack_bytes":meta["stack_bytes"],
            "storage":storage,"phase_calls":1,"paired_schedule":schedule,
        }
    assert form_receipts[arm]["original"]==form_receipts[arm]["decoded"]
checked=directory/"edge-B/qualification.json"
strict=directory/"strict-changed/qualification.json"
assert read(strict)["complete"] and read(strict)["calls_timed"]==0
witness=read(checked)
assert all(v["folds"] for name,items in witness.items() if name!="forward" for v in items.values())
assert all(not v["folds"] for v in witness["forward"].values())
n=next(case for case in read(FIXTURE/"cases.json")["cases"] if case["name"]=="durbin")["inputs"]["n"]["u64"]
pair=sum(k//2 for k in range(1,n))
tail=sum(k%2 for k in range(1,n))
write(directory/"physical.json",{
    "forms":form_receipts, "nonempty_dots":n-1, "source_terms":sum(range(1,n)),
    "paired_multiply_iterations":pair,"scalar_multiply_tails":tail,
    "scope": "Source-derived reached prefix counts for the normal finite MINI input. The two additions stay scalar and in source order.",
    "same_phase_ordinary_fold_recovery":True,
    "edge_witness_sha256":sha(checked),"changed_strict_c_witness_sha256":sha(strict),
    "matched_calls":sum(rec["calls"] for case in witness.values() for form in case.values() for rec in form["runs"].values()),
})
print(f"One admitted private phase; {pair} paired multiplies and {tail} ordered scalar tails across {n-1} folds.")
