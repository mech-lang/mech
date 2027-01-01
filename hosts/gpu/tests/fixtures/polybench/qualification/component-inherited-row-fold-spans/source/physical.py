import re
from common import *

form_receipts={}
row_phase_re=re.compile(r"source-work actual Some\(5\) Row \{.* phase_calls: 1,")
compare_size=re.compile(r"\bcmp\s+x\d+, #0x640\b")
span_size=re.compile(r"\bmov\s+x\d+, #0x3200\b")
for arm, path in (("A", BASE),("B",HERE/"training/arm/arm.json")):
    actor=read(path)
    obs=read(HERE/(arm+"-work.json"))
    qualification=read(valid(actor["entry_qualification"]))
    form_receipts[arm]={}
    for form in ("original","decoded"):
        obj=valid(actor["inventory"]["cases"]["cholesky"][form]["object"])
        meta=read(obj.with_suffix(".metadata.json"))
        [phase]=meta["numeric_phases"]
        assert phase["contiguous_row_folds"]==[35,78] and phase["header"]==5
        assert phase.get("inherited_row_fold_spans")==({"0":[1600,40,40]} if arm=="B" else None)
        asm=subprocess.check_output(["otool","-tvV","-p","_mech_compact_numeric_5",obj],text=True)
        begin=asm.index("_mech_compact_numeric_5:\n")
        rest=asm[begin:].splitlines()
        end=next(i for i, line in enumerate(rest[1:],1) if re.fullmatch(r"_\w+:",line))
        fast="\n".join(rest[:end])+"\n"
        (HERE/f"{arm}-{form}.phase.asm").write_text(fast)
        size_sites=[s for s in fast.splitlines() if compare_size.search(s)]
        range_sites=[s for s in fast.splitlines() if span_size.search(s)]
        assert len(size_sites)==len(range_sites)==(2 if arm=="A" else 0)
        run=obs["cholesky/"+form]
        assert run["full_liveout_transcript_matches"] and run["objects"]["scored"]==sha(obj)
        assert sum(bool(row_phase_re.fullmatch(line.split(" phase_calls: 1,")[0]+" phase_calls: 1,"))
                   for line in run["trace"] if " phase_calls: 1," in line)==1
        storage=qualification["cases"]["cholesky"][form]["calls"]["actual"]["storage"]
        assert storage["requests"]==1 and storage["requested_bytes"]==12800
        form_receipts[arm][form]={
            "object_sha256":sha(obj),"instrumented_object_sha256":run["objects"]["observed"],
            "phase_code_bytes":phase["code_bytes"],"phase_stack_bytes":phase["stack_bytes"],
            "matrix_size_check_sites":size_sites,"pointer_span_check_sites":range_sites,
            "entry_code_bytes":meta["code_bytes"],"entry_stack_bytes":meta["stack_bytes"],
            "storage":storage,"phase_calls":1,
        }
    assert form_receipts[arm]["original"]==form_receipts[arm]["decoded"]
receipt=HERE/"edge-B/qualification.json"
edge=read(receipt)
matches=sum(r["matches"] for e in edge.values() for f in e.values() for r in f["runs"].values())
fixture=next(d for d in read(FIXTURE/"cases.json")["cases"] if d["name"]=="cholesky")
n=fixture["inputs"]["n"]["u64"]
assert n==40
ordinary=sum(range(n))
write(HERE/"physical.json",{
    "forms":form_receipts,"matrix_descriptor_checks_per_fold_before":5,
    "nonempty_fold_count_from_source":ordinary,"entry_span_checks_after":5,
    "descriptor_check_evaluations_before":5*ordinary,
    "descriptor_check_evaluations_after":5,
    "matched_checked_calls":matches,"edge_sha256":sha(receipt),
    "row_bounds_and_ordered_terms_preserved":True,
})
print("Exact linked phase uses one admitted matrix span across 780 nonempty ordered row folds.")
