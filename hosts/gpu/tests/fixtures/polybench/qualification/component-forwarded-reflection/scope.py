"""Compare identical wrapper and fixture inputs, including untouched performance controls."""
from common import *

old, new = map(read, (BASE,HERE/"qualified/arm/arm.json"))
expected = set(GROUPS[HERE.name])
assert old["host"]["sha256"] == new["host"]["sha256"]
receipt = {}
for name in new["inventory"]["cases"]:
    receipt[name] = {}
    for form in ("original","decoded"):
        details = receipt[name][form] = {}
        for label, arm in (("A",old),("B",new)):
            worker = arm["inventory"]["cases"][name][form]
            whole = arm["boundary_workers"]["cases"][name][form]["whole"]
            details[label] = {
                "object": sha(valid(worker["object"])), "entry": sha(valid(worker["worker"])),
                "whole": sha(whole["argv"][0]), "liveout": whole["actual"]["liveout_sha256"],
                "source": worker["source_sha256"], "packets": worker["packets_sha256"],
            }
            assert details[label]["whole"] == whole["sha256"]
        for key in ("source","packets","liveout"):
            assert details["A"][key] == details["B"][key], (name,form,key)
        for key in ("object","entry","whole"):
            assert (details["A"][key] != details["B"][key]) == (name in expected), (name,form,key)
write(HERE/"focused-scope.json", {"qualified_cases":len(receipt), "cases":receipt,
                               "changed_cases":sorted(expected)})
print("Verified focused scope on",len(receipt),"programs",flush=True)
