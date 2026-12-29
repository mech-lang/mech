"""Independent, untimed admission tests. No timing fixture is edited."""
import json,subprocess
from pathlib import Path
from recover_workers import read,write
stem='inactive-suffixes'
folder=Path(stem+'-proof/variation')
driver=Path(stem+'-compiler/candidate-driver').resolve()
fixture=Path('cases/md-grid/stock')
original=(fixture/'main.mec').read_text()
test='slot % 10u64 >= counts[slot / 10u64 + 1u64]'
msg='unused-particle(counts, i) -> :Particle(fx, fy, fz, i + 1u64)'
assert original.count(test)==1 and original.count(msg)==1
checks={
 'partial':(original.replace('i > 640u64','i > 637u64'),(637,10)),
 'otherwidth':(original.replace(test,test.replace('10u64','13u64')),(640,13)),
 'swapped':(original.replace(test,'counts[slot / 10u64 + 1u64] <= slot % 10u64'),(640,10)),
 'strict':(original.replace(test,test.replace(' >= ',' > ')),(640,10)),
 'wronggroup':(original.replace(test,test.replace('/ 10u64','/ 13u64')),None),
 'prefix':(original.replace(test,test.replace(' >= ',' < ')),None),
 'equality':(original.replace(test,test.replace(' >= ',' == ')),None),
 'differentstep':(original.replace(msg,msg.replace('+ 1u64','+ 2u64')),None),
 'changedstate':(original.replace(msg,msg.replace('fx, fy','fy, fx')),None),
 'overflow':(original.replace('i > 640u64','i > 18446744073709551612u64'),None)
}
records={}
for key,(source,expected) in checks.items():
 assert source!=original
 dest=folder/key
 dest.mkdir(parents=True,exist_ok=True)
 (dest/'variation.mec').write_text(source)
 info=[]
 for mode in ('emit-compact','emit-compact-decoded'):
    proc=subprocess.run([driver,'variation.mec',(fixture/'typed-inputs.json').resolve(),'0',mode+'=entry.o'],cwd=dest,text=True,capture_output=True)
    (dest/(mode+'.log')).write_text(proc.stderr+'\n'+proc.stdout)
    assert proc.returncode==0 and json.loads(proc.stdout)['status']=='ok',(key,mode,proc.stderr[-260:],proc.stdout[-260:])
    meta=read(dest/'entry.metadata.json')
    runs=meta.get('inactive_suffix_runs',[])
    assert [(r['last'],r['group_width']) for r in runs]==([expected] if expected else []),(key,runs)
    info.append((mode,runs,meta['object_sha256']))
 print(key,expected)
 records[key]=info
write(folder/'results.json',records)
