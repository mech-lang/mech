from common import *

forms = {}
for form in ("original","decoded"):
    forms[form] = {}
    for role, ref in (("A",BASE),("B",HERE/"training/arm/arm.json")):
        arm_info = read(ref)
        lowered = arm_info["inventory"]["cases"]["atax"][form]
        obj = valid(lowered["object"])
        meta = read(obj.with_suffix(".metadata.json"))
        run = read(valid(arm_info["entry_qualification"]))["cases"]["atax"][form]["calls"]["actual"]
        route=meta.get("automatic_matrix_storage")
        stats=run["storage"]
        all_ok=(2,640,640) if role=="A" else (1,336,336)
        assert (stats["requests"],stats["requested_bytes"],stats["peak_payload_bytes"])==all_ok
        assert stats["zeroed_bytes"]==stats["copied_bytes_runtime_counter"]==0
        view=meta["transpose_product_views"]
        assert view==[{"producer":2,"consumer":4,"selected":True}],view
        if role=="A":
            assert route is None
        else:
            assert route["selected"]
            plan=route["plan"]
            first,last=plan["steps"]
            assert first["storage"]=={"scratch_slot":0}
            assert first["transpose_checks"]==[{"site":view[0]["producer"],"input":0}]
            assert first["last_use"]==1 and last["transposed_left"] and last["storage"]=="result"
            assert last["operands"]==[0,first["output"]]
            assert plan["scratch_slots"]==1
        forms[form][role] = {
            "object_sha256":sha(obj), "object_bytes":obj.stat().st_size,
            "storage":stats, "transpose":view, "automatic_storage":route,
        }
assert forms["original"]==forms["decoded"]
edges=HERE/"edge-B/qualification.json"
dire=HERE/"direct-B/qualification.json"
checks=sum(run["calls"] for source in read(edges).values() for form in source.values()
           for run in form["runs"].values())
assert read(dire)["complete"]
cases=read(FIXTURE/"cases.json")["cases"]
atax=next(c for c in cases if c["name"]=="atax")
shape=atax["inputs"]["A"]["shape"]
assert shape==[38,42]
write(HERE/"physical.json",{
    "forms":forms,"checked_calls_per_compiler":checks,
    "edge_receipt_sha256":sha(edges),"direct_receipt_sha256":sha(dire),
    "intermediate_scratch_cells":shape[0],"intermediate_scratch_bytes":8*shape[0],
    "removed_payload_requests":1,"removed_requested_payload_bytes":8*shape[0],
    "matrix_terms_before":2*shape[0]*shape[1],"matrix_terms_after":2*shape[0]*shape[1],
})
