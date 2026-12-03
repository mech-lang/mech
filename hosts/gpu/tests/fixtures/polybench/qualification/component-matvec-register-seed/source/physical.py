"""Count the reached forward accumulator loads in both linked source forms."""
from pathlib import Path
import json
import runpy
import sys

root = Path(__file__).resolve().parent
tools = root.parent/"row-run-projection-suite"
sys.path.insert(0,str(tools))
helper=runpy.run_path(str(tools/"count-native.py"))
prior = root.parent/"whole-tagged-numeric-phase/qualified-frozen/entry"
next_entry = root/"training/entry"
sites = {
    "bicg":{
        "A":([0x354,0x440,0x4dc],[0x364,0x458,0x530],None),
        "B":([0x4f8,0x5e0,0x680],[0x508,0x5f8,0x6d4],0x45c),
    },
    "mvt":{
        "A":([0x518,0x6c0,0x75c],[0x528,0x6d8,0x7b0],None),
        "B":([0x6b4,0x858,0x8f8],[0x6c4,0x870,0x94c],0x620),
    },
}
result={}
for name, roles in sites.items():
    by_role = {}
    for role,(loads,stores,seed) in roles.items():
        forms = {}
        for form in ("original","decoded"):
            source = (prior if role=="A" else next_entry)/name/form
            op=helper["disassemble"](source/"entry.o")
            for load,store in zip(loads,stores):
                assert op[load]["op"]=="ldr" and op[store]["op"]=="str"
                assert op[load]["args"].split(",")[1:]==op[store]["args"].split(",")[1:]
            probes={**dict.fromkeys(loads,"forward_load"),**dict.fromkeys(stores,"continued_store")}
            if seed:
                assert op[seed]["op"]=="str"
                address=op[seed]["args"].split(",")[1:]
                armed=[op[at] for at in range(seed-88,seed,4)]
                assert not any(x["op"]=="ldr" and x["args"].split(",")[1:]==address for x in armed)
                probes[seed]="first_store"
            counted=helper["run_counts"](source,root/"probes"/name/role/form,"mech_compact_closed_v2",probes)
            rec={k:sum(item["hits_per_call"] for item in counted["sites"] if item["group"]==k)
                 for k in ("forward_load","continued_store","first_store")}
            storage=json.loads(((prior if role=="A" else next_entry)/"qualification.json").read_text())["cases"][name][form]["calls"]["actual"]["storage"]
            forms[form]={"object":counted["object_sha256"],"memory":storage,**rec}
        assert forms["original"]==forms["decoded"]
        by_role[role]=forms
    a,b=[by_role[role]["original"] for role in ("A","B")]
    rows=b["first_store"]
    assert rows>0 and a["forward_load"]-b["forward_load"]==rows
    assert a["continued_store"]==b["continued_store"]+rows
    assert a["memory"]["zeroed_bytes"]==rows*8 and b["memory"]["zeroed_bytes"]==0
    assert a["memory"]["requested_bytes"]==b["memory"]["requested_bytes"]
    result[name]={"forms":by_role,"removed_forward_loads":rows,"removed_zero_bytes":rows*8}
    print(name,a["forward_load"],b["forward_load"],a["memory"]["zeroed_bytes"],b["memory"]["zeroed_bytes"])
(root/"physical.json").write_text(json.dumps(result,indent=2)+"\n")
