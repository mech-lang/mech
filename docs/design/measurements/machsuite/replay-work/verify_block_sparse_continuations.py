"""Compare every output bit, failure origin and allocation with the accepted compiler."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from itertools import product
import re
import sys

from recover_workers import digest,write

parent,candidate,root = [Path(name).resolve() for name in sys.argv[1:]]
template=Path("streamed-padding-keys-direct.py").read_text().split("def compare(pair):")[0]
def compare(spec):
    (length,width,values),form=spec
    # Keep the linked typed probe and vary the number of rows through
    # the mask edge, multiple blocks, odd tails and streamed cutover.
    code=re.sub(r'(?<![0-9A-Za-z_])33(?![0-9])',str(length),template)
    code=code.replace(":Step(first, 0.0)",":Step(first, -0.0)").replace(".fold(0.0f64,", ".fold(-0.0f64,")
    env={}
    exec(compile(code,"fixed-sparse-typed-probe","exec"),env)
    folder=root/f"{length}x{width}x{values}"/form
    a,old=env["build"](parent,folder/"before",form,width,values)
    b,new=env["build"](candidate,folder/"after",form,width,values)
    count=(width+1)*width*16
    assert len(a.splitlines())==count
    assert a==b, next((row for row in zip(a.splitlines(),b.splitlines()) if row[0]!=row[1]),"")
    changed = (old != new)
    should_change=8<=width<=16 and length>=64 and length*(2*width+1)+values<=16384
    assert changed==should_change,(spec,old,new)
    print(spec,count,changed,flush=True)
    return str(folder.relative_to(root)), dict(cases=count,changed=changed,before=old,after=new,
        digest=digest(folder/"after/probe.stdout"))
cases=[(63,8,31),(64,8,31),(65,9,37),(66,11,4),(67,16,37),(127,13,37),
       (128,10,37),(129,12,37),(159,15,31),(131,7,37),(131,17,37),
       (130,8,16384-130*17),(130,8,16384-130*17+1)]
with ThreadPoolExecutor(max_workers=3) as pool:
    results=dict(pool.map(compare,product(cases,("original","decoded"))))
write(root/"results.json",results)
print(sum(r["cases"] for r in results.values()),"checks",flush=True)
