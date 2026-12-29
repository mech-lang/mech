from pathlib import Path
from recover_workers import run,write,read
from sys import argv
import json
base=Path(argv[1]).resolve()
src="xs := values<[f64]:1,17>\nfresh := [xs[i] + 2.0 | i <- 1u64..=17u64]\nscaled := fresh / divisor<f64>\nscaled\n"
def variants(s):
    return {'last':s, 'live':s.removesuffix('scaled\n')+'(fresh, scaled)\n',
        'external':s.replace('fresh /','xs /'),
        'alias':s.replace('fresh / divisor<f64>',"fresh / fresh'"),
        'reverse':s.replace('fresh / divisor<f64>','divisor<f64> / fresh'),
        'scalar':s.replace('fresh / divisor<f64>','fresh * divisor<f64>')}
for name,s in variants(src).items():
    p=Path(argv[2],name)
    p.mkdir(parents=True,exist_ok=True)
    inp={'values':dict(shape=[1,17],element='f64',values=[i/7 for i in range(17)])}
    if 'divisor' in s:inp['divisor']=2.125
    write(p/'inputs.json',inp)
    (p/'main.mec').write_text(s)
    r=json.loads(run([base,'main.mec','inputs.json','0','emit-compact=entry.o'],p,'compile'))
    if r['status']!='ok':
        print(name,str(r)[:280])
        continue
    meta=read(p/'entry.metadata.json')
    print(name,[v for k,v in meta.items() if 'reuse' in k],meta['output_words'])
