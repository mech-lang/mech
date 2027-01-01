import re

from common import *

rows = re.compile(r"source-work actual Some\((\d+)\) Row \{ (.+) \}")
source_work = {r: read(HERE/(r+"-work.json")) for r in "AB"}
entries = {}
for role, path in (("A", BASE), ("B", HERE/"training/arm/arm.json")):
    arm_info=read(path)
    qualification=read(valid(arm_info["entry_qualification"]))
    entries[role]={}
    for form in ("original","decoded"):
        obj=valid(arm_info["inventory"]["cases"]["atax"][form]["object"])
        route=read(obj.with_suffix(".metadata.json"))["automatic_matrix_storage"]
        assert route["plan"]["scratch_slots"]==1  # Buffered wide route.
        runtime=qualification["cases"]["atax"][form]["calls"]["actual"]["storage"]
        assert (runtime["requests"],runtime["requested_bytes"],runtime["peak_payload_bytes"])==(1,336,336)
        trace=source_work[role]["atax/"+form]
        assert trace["full_liveout_transcript_matches"] and trace["objects"]["scored"]==sha(obj)
        sites={}
        for row in trace["trace"]:
            if match:=rows.fullmatch(row):
                sites[match[1]]={k:int(v) for item in match[2].split(", ") for k,v in [item.split(": ")]}
        cells={site: values["materialized_cells"] for site,values in sites.items()}
        assert cells.get("3",0)==(38 if role=="A" else 0),(role,form,sites)
        assert cells["4"]==42,(role,form,sites)
        streaming=route.get("streamed_column_product")
        if role=="A":
            assert streaming is None
        else:
            assert streaming["reached_scratch_slots"]==0
            assert streaming["arithmetic"]["symbol"]=="mech_compact_f64_streamed_product_column"
            assert streaming["arithmetic"]["stack_bytes"]<route["arithmetic"]["stack_bytes"]
        entries[role][form]={
            "object_sha256":sha(obj), "object_bytes":obj.stat().st_size, "stages":cells,
            "arithmetic":route["arithmetic"],"streamed_arithmetic":streaming,
            "storage":runtime, "observer_object":trace["objects"]["observed"],
        }
        assert read(HERE/"edge-B/qualification.json")["composed"][form]["streamed"]
    assert entries[role]["original"]==entries[role]["decoded"]
receipt=HERE/"edge-B/qualification.json"
checks=sum(r["calls"] for src in read(receipt).values() for form in src.values() for r in form["runs"].values())
direct=HERE/"direct-B/qualification.json"
assert read(direct)["complete"]
write(HERE/"physical.json",{
    "forms":entries,"removed_intermediate_stores":38,"removed_intermediate_bytes":304,
    "producer_dots_before":38,"producer_dots_after":38,
    "checked_calls_per_compiler":checks, "edges_sha256":sha(receipt), "direct_sha256":sha(direct),
    "output_updates":"Each completed dot updates the final output in ascending shared-axis order. This dispatch changes final output loads and stores.",
})
print("Both forms eliminate the 38-cell intermediate and enter the stack-free product schedule.")
