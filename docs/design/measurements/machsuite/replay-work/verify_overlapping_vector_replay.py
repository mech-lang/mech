"""Compare complete descriptor, error, payload and allocation behavior for six windows."""
from concurrent.futures import ThreadPoolExecutor
from itertools import product
from pathlib import Path
import sys

from recover_workers import write
from verify_widening_replay import probe

before, after, out = [Path(p).resolve() for p in sys.argv[1:]]

def verify(job):
    kernel,size,form=job
    key=Path(kernel,size,form)
    a=probe(before/key,out/key/'before')
    b=probe(after/key,out/key/'after')
    assert a==b, key
    rows=[line for line in a.splitlines() if line.startswith('case ')]
    assert rows and any(' overflow ' in row for row in rows)
    assert any(' denied ' in row for row in rows)
    print(key,len(rows),flush=True)
    return str(key),len(rows)

with ThreadPoolExecutor(max_workers=3) as pool:
    result = dict(pool.map(verify,product(('stencil2d','stencil3d'),
                        ('small','stock','large'), ('original','decoded'))))
write(out/'results.json',result)
print(sum(result.values()),'linked checks')
