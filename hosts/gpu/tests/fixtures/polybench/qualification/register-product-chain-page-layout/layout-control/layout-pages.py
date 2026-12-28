"""Bind the two reached loop backedges to the verified call target pages."""
from pathlib import Path
import hashlib
import json
import runpy
import struct
import subprocess
from common import BASE

here=Path(__file__).resolve().parent
tool=runpy.run_path(here/"crossover.py")
selected=tool["bodies"]()["A"]
page=int(subprocess.check_output(["getconf","PAGESIZE"],text=True))
assert page>0 and page & (page-1)==0
baseline=BASE.parent.parent/"entry/2mm/original/entry.o"
base_address=tool["symbol"](baseline,"A")
trace=json.loads((here/"reach/A/original/counts.json").read_text())
assert hashlib.sha256(baseline.read_bytes()).hexdigest()==trace["object_sha256"]
counts={site["object_offset"]:site["hits_per_call"] for site in trace["sites"] if site["group"]=="cmp"}
products={}
for name,header,latch in (("first",0x6fc,0x7a0),("second",0x568,0x630)):
    branch,=struct.unpack_from("<I",selected,latch)
    assert branch >> 26 == 0b000101
    delta=branch & 0x3ffffff
    if delta & 0x2000000:
        delta-=0x4000000
    assert latch+delta*4==header
    visits=counts[base_address+header]
    assert visits>1
    products[name]={"header_offset":hex(header),"backedge_offset":hex(latch),"header_visits_per_call":visits}

results={}
for lane in ("whole","entry"):
    actors=json.loads((here/"identical-bodies"/lane/"actors.json").read_text())
    results[lane]={}
    for role,details in actors["linked"].items():
        assert hashlib.sha256(selected).hexdigest()==details["body_sha256"]
        start=int(details["target"],16)
        ends={}
        for key,loop in products.items():
            header=start+int(loop["header_offset"],16)
            latch=start+int(loop["backedge_offset"],16)
            ends[key]={"header":hex(header),"backedge":hex(latch),
                       "crosses_page":header//page!=latch//page}
        results[lane][role]={"body_start":hex(start),"body_bytes":len(selected),"products":ends}

record={"page_bytes":page,"selected_body_sha256":hashlib.sha256(selected).hexdigest(),
        "loop_sites":products,"by_boundary":results}
print(json.dumps(record,indent=2))
