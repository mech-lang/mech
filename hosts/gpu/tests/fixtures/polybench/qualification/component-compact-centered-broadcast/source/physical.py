"""Verify linked source work for centering plus last-use normalization."""
import re
from common import HERE, read, sha, valid, write

arms = {role:read(valid(ref)) for role,ref in read(HERE/"arms.json").items()}
work = {"A":read(HERE/"baseline-work.json"), "B":read(HERE/"candidate-work.json")}
q = {role:read(valid(arm["entry_qualification"])) for role,arm in arms.items()}
pattern = re.compile(r"source-work actual Some\((\d+)\) Row \{ (.+) \}")
forms = {}
def rows(work):
    parsed={}
    for line in work["trace"]:
        if match:=pattern.fullmatch(line):
            parsed[match[1]]={key:int(value) for field in match[2].split(", ")
                             for key,value in [field.split(": ")]}
    return parsed
for form in ("original","decoded"):
    pair = {}
    for role,arm in arms.items():
        entry = valid(arm["inventory"]["cases"]["correlation"][form]["object"])
        meta = read(entry.with_suffix(".metadata.json"))
        diagnostic = work[role][f"correlation/{form}"]
        assert diagnostic["full_liveout_transcript_matches"] and diagnostic["objects"]["scored"]==sha(entry)
        pair[role]={
            "storage":q[role]["cases"]["correlation"][form]["calls"]["actual"]["storage"],
            "source_work":rows(diagnostic),
            "object_sha256":sha(entry),
            "source_work_sha256":diagnostic["objects"]["observed"],
            "fused_ordered_sums":meta.get("fused_ordered_sums",[]),
            "division_reuse":meta.get("pointwise_division_reuse",[]),
            "text_bytes":meta["code_bytes"],
            "stack_bytes":meta["stack_bytes"],
        }
    before,after=pair["A"],pair["B"]
    broadcast=[recipe for recipe in after["fused_ordered_sums"] if recipe.get("consumer_broadcast")]
    assert len(broadcast)==1 and len(broadcast[0]["operations"])==3
    keep=[recipe for recipe in after["fused_ordered_sums"] if not recipe.get("consumer_broadcast")]
    assert before["fused_ordered_sums"]==keep
    for first in broadcast[0]["operations"][:-1]:
        assert before["source_work"][str(first)]["requested_bytes"] == 224
        assert str(first) not in after["source_work"]
    final=str(broadcast[0]["operations"][-1])
    assert before["source_work"][final]["requested_bytes"]==after["source_work"][final]["requested_bytes"]==7168
    assert before["source_work"][final]["materialized_cells"]==after["source_work"][final]["materialized_cells"]==896
    assert len(after["division_reuse"])==1
    site=str(after["division_reuse"][0]["site"])
    assert before["source_work"][site]["requested_bytes"]==7168
    assert after["source_work"][site]["requested_bytes"]==0
    assert after["source_work"][site]["materialized_cells"]==896
    for role,requests,size,peak in [("A",8,21728,14560),("B",5,14112,13440)]:
        storage=pair[role]["storage"]
        assert (storage["requests"],storage["requested_bytes"],storage["peak_payload_bytes"])==(requests,size,peak)
        assert storage["zeroed_bytes"]==storage["copied_bytes_runtime_counter"]==0
    forms[form]=pair
assert forms["original"]==forms["decoded"]
qualified=read(HERE/"edge-B/qualification.json")
checks=sum(r["cases"] for fixture in qualified["sources"].values() for form in fixture.values()
           for r in form["checks"].values())
write(HERE/"physical.json",{
    "forms":forms,
    "allocations_removed":3,
    "requested_bytes_removed":7616,
    "intermediate_mean_cells_removed":56,
    "normalization_stores":896,
    "edge_checks":checks,
    "edge_evidence_sha256":sha(HERE/"edge-B/qualification.json"),
})
print("Verified two eliminated mean vectors and the reused normalization bank on both linked forms.")
