from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from recover_workers import read,digest,write,run
import sys,json
stem,prev=sys.argv[1:]
root=Path.cwd()
driver=root/(stem+'-compiler')/'candidate-driver'
baseline=read(root/(prev+'-qualified')/'qualification.json')
out=root/(stem+'-probe-objects')
def check(item):
    key,base=item
    cwd=out/key
    cwd.mkdir(parents=True)
    data=root/'cases'/key
    res=json.loads(run([driver,data/'main.mec',data/'typed-inputs.json','0','emit-compact=entry.o'],cwd,'compile'))
    assert res['status']=='ok',res
    meta=read(cwd/'entry.metadata.json')
    sha=digest(cwd/'entry.o')
    assert sha==meta['object_sha256']
    same=base['original']['object_sha256']==sha
    if not same:print(key,base['original']['code_bytes'],meta['code_bytes'],base['original']['stack_bytes'],meta['stack_bytes'],flush=True)
    return key,dict(sha256=sha,changed=not same)
with ThreadPoolExecutor(max_workers=3) as workers:
    results=dict(workers.map(check,baseline.items()))
assert len(results)==30
write(out/'results.json',results)
