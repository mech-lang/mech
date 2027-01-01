"""Account for direct SP-relative stores to the row-pair matrix bank."""
import re
from common import *

shape=next(c for c in read(FIXTURE/"cases.json")["cases"] if c["name"]=="2mm")["inputs"]
rows=shape["A"]["shape"][0]
width=shape["B"]["shape"][1]
path=HERE/"physical-work.json"
data=read(path)
for form,summary in data["B"].items():
    receipt=HERE/"reach/B"/form/"counts.json"
    assert sha(receipt)==summary["counts_sha256"]
    trace=read(receipt)
    scratch=[]
    for site in trace["sites"]:
        if site["group"]!="stack vector writes" or not site["hits_per_call"]:
            continue
        match=re.fullmatch(r"q\d+, \[sp(?:, #(\d+))?\]",site["args"])
        assert site["op"] in ("str","stur") and match,site
        assert site["hits_per_call"]==rows//2,site
        scratch.append(int(match[1] or "0"))
    assert sorted(scratch)==list(range(0,2*width*8,16)),scratch
    writes=summary["counts"].pop("stack vector writes")
    assert writes==len(scratch)*rows//2
    summary["counts"]["bank vector writes"]+=writes
    summary["counts"]["direct matrix stack vector writes"]=writes
    summary["distinct_written_matrix_stack_bytes"]=16*len(scratch)
    summary["direct_matrix_stack_offsets"]=sorted(scratch)
write(path,data)
print("Verified each SP-relative vector store is part of the two-row intermediate.",flush=True)
