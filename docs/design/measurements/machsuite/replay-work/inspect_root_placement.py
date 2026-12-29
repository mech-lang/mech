from pathlib import Path
from check_sparse_placement import NM
from recover_workers import read,digest,write
from statistics import geometric_mean,median
import subprocess,sys,re
stem=sys.argv[1]
d=Path(stem+'-matched')
sizes=sys.argv[3:] or ['small','stock','large']
rows={}
for size in sizes:
    case=sys.argv[2]+'/'+size if len(sys.argv)>2 else 'ellpack/'+size
    diag=Path(stem+'-placement-'+size)
    measurements=read(d/'results.json')
    plan=read(d/'plan.json')
    controlled=read(diag/'results.json')
    for lane in ['whole','entry']:
        pairs=[('main',plan['actors'][lane][case],measurements[lane]['cases'][case])]
        for k,actors in read(diag/'plan.json')['actors'].items():
            l,pad=k.split('/')
            if l==lane:pairs.append((pad,actors,controlled[l]['placement'][pad]))
        for pad,pair,point in pairs:
            offsets={}
            for role in ['A','B']:
                actor=pair[role]
                binary=Path(actor['path'])/actor['binary']
                assert digest(binary)==actor['binary_sha256']
                symbols=subprocess.check_output([NM,'-n',binary],text=True)
                [addr]=re.findall(r'(?m)^([a-f0-9]+) [tT] _mech_compact_closed_v2$',symbols)
                offsets[role]=int(addr,16)
            print(size,lane,pad,hex(pair['A']['entry_address']%16384),*[hex(x%16384) for x in offsets.values()],*[round(point[k]['ratio'],3) for k in ['baseline','candidate','speedup']])
            rows[size+'/'+lane+'/'+pad]=dict(leaf=offsets,entry=pair['A']['entry_address'],point=point)
write(Path(stem+'-placement-census.json'),rows)
