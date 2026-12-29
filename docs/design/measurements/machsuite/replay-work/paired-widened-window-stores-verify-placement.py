"""Verify the two separate relinks per size without adding them to primary estimates."""
from pathlib import Path
from recover_workers import read,digest
from statistics import median
from collections import Counter,defaultdict
from time_recovered_matrix import KEYS,PAIRS
import json
s='paired-widened-window-stores'
official=Path(s+'-matched')
selection=read(official/'results.json')
receipt={}
for case in ('stencil2d/small','stencil2d/stock','stencil2d/large','stencil3d/small','stencil3d/stock','stencil3d/large'):
    kernel,size=case.split('/')
    d=Path(s+'-placement-'+kernel+'-'+size)
    results=read(d/'results.json')
    assert results['plan_sha256']==digest(d/'plan.json')
    assert results['observations_sha256']==digest(d/'observations.jsonl')
    p=read(d/'plan.json')
    assert p['diagnostic_of_sha256']==digest(official/'results.json')
    assert p['baseline']==selection['baseline'] and p['candidate']==selection['candidate']
    assert p['case']==case
    samples=[json.loads(line) for line in (d/'observations.jsonl').read_text().splitlines()]
    schedule=[(i,*step) for i,block in enumerate(p['schedule']) for step in block]
    assert len(samples)==len(schedule)==192
    seen=defaultdict(list)
    for shape,t in zip(schedule,samples,strict=True):
        assert shape==(t['block'],t['boundary'],t['placement'],t['order'])
        assert list(t['order'])==list(t['time_ns'])
        seen[t['boundary'],format(t['placement'],'04x')].append(t['time_ns'])
    assert len(seen)==4
    for (lane,offset),times in seen.items():
        actors=p['actors'][lane+'/'+offset]
        assert actors['A']['entry_address']==actors['B']['entry_address']
        assert actors['A']['entry_address']%16384==int(offset,16)
        for who,actor in actors.items():
            assert digest(Path(actor['path'])/actor['binary'])==actor['binary_sha256']
            if who!='C':
                assert digest(Path(actor['path'])/'entry.o')==actor['object_sha256']==digest(Path(('bulk-zero-affine-fill' if who=='A' else s)+'-qualified',kernel,size,'original','entry.o'))
        assert len(times)==48 and sorted(Counter(''.join(x) for x in times).values())==[8]*6
        mid={actor:median(x[actor] for x in times) for actor in 'ABC'}
        for k,(x,y) in zip(KEYS,PAIRS,strict=True):
            assert mid[x]/mid[y]==results[lane]['placement'][offset][k]['ratio']
    receipt[case] = {
        lane: {offset: pnt for offset,pnt in results[lane]['placement'].items()}
        for lane in ('whole','entry')
    }
    print(d,len(samples),'diagnostic triplets verified')
    for lane,row in receipt[case].items():
        print(case,lane,[(m,[round(100*(v-1),1) for v in [point['speedup']['ratio'],*point['speedup']['ci95']]])
                         for m,point in row.items()],flush=True)
from recover_workers import write
write(Path(s+'-diagnostic-audit.json'),receipt)
