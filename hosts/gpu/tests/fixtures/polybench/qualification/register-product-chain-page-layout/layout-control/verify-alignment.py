"""Verify exact arithmetic bytes with and without executable-page placement."""
import hashlib
from pathlib import Path
import re
import runpy
import subprocess
from common import HERE, SCRATCH, read, write

tool=runpy.run_path(HERE/"crossover.py")
role="B"
symbol="_mech_compact_f64_products_register_rows"
page=int(subprocess.check_output(["getconf","PAGESIZE"],text=True))
cases={}
for form in ("original","decoded"):
    records={}
    content=[]
    for label,root in (("natural",SCRATCH/"carried-broadcast-product-chain"),("aligned",HERE)):
        stage=root/"qualified/entry/2mm"/form
        math=read(stage/"entry.metadata.json")["automatic_matrix_storage"]["register_product_chain"]["arithmetic"]
        raw=tool["extract"](stage/"entry.o",math["code_bytes"],role)
        content.append(raw)
        lanes={}
        for boundary,worker in (
            ("entry",stage/"worker"),
            ("whole",root/"qualified/arm/whole/arm/2mm"/form/"worker"),
        ):
            current=tool["symbol"](worker,role)
            start,code=tool["text_section"](worker.read_bytes())
            offset=current-start
            assert code[offset:offset+len(raw)]==raw
            confined=current//page==(current+len(raw)-1)//page
            if label=="aligned":
                assert current%4096==0 and confined
            lanes[boundary]={"function_address":hex(current),"one_executable_page":confined}
        records[label]={"arithmetic_sha256":hashlib.sha256(raw).hexdigest(),"bytes":len(raw),"boundaries":lanes}
    assert content[0]==content[1]
    cases[form]=records
write(HERE/"placement.json",{"page_bytes":page,"alignment_bytes":4096,"cases":cases})
print("Matched all arithmetic bytes and verified executable-page placement in all four linked forms.")
