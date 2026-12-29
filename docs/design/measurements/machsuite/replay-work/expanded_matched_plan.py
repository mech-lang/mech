"""One prespecified extension for a new, combined revision. No adaptive stopping."""
from collections import Counter,defaultdict
from itertools import permutations
from random import Random
from pathlib import Path
from recover_workers import digest,read,write,expected
from time_recovered_matrix import sample
import json,sys
LAYOUTS=('root','2e00','2e80','divide')
EXTRA=144
def declare(stem,cases):
    assert not Path(stem+"-matched").exists()
    rng=Random(734495)
    keys=[(case,lane,layout) for case in sorted(cases) for lane in ('whole','entry') for layout in LAYOUTS]
    orders={key:[''.join(seq)for seq in permutations('ABC')]*(EXTRA//6) for key in keys}
    for v in orders.values():rng.shuffle(v)
    schedule=[]
    for i in range(EXTRA):
        rng.shuffle(keys)
        schedule.append([(*key,orders[key][i]) for key in keys])
    d=Path(stem+'-precision')
    d.mkdir()
    write(d/'plan.json',dict(stem=stem,counts=[48,EXTRA],cases=sorted(cases),digest=digest(Path(__file__)),schedule=schedule))
    return digest(d/'plan.json')
def cohort(stem,cases):
    a=read(Path(stem+'-matched/plan.json'))['actors']
    h=read(Path(stem+'-aligned-arithmetic/plan.json'))['workers']
    result={}
    for case in cases:
        q=read(Path(stem+'-placement-'+case.replace('/','-')+'/plan.json'))['actors']
        for lane in ('whole','entry'):
            for layout,x in zip(LAYOUTS,[a[lane][case],q[lane+'/2e00'],q[lane+'/2e80'],h[lane+'/'+case]['actors']],strict=True):
                assert x['C']==a[lane][case]['C']
                for actor in x.values():
                    assert digest(Path(actor['path'])/actor['binary'])==actor['binary_sha256']
                result[case,lane,layout]=x
    return result
def measure(stem,verify):
    main=read(Path(stem+'-experiment-plan.json'))
    d=Path(stem+'-precision')
    plan=read(d/'plan.json')
    assert digest(d/'plan.json')==main['precision_plan'] and digest(Path(__file__))==plan['digest']
    cases=plan['cases'];assert set(cases)==set(main['changed'])
    actors=cohort(stem,cases)
    fixtures={k:expected(k) for k in cases}
    assert len(plan['schedule'])==EXTRA
    path=d/'observations.jsonl'
    if not verify:
        with path.open('x') as f:
            for i,block in enumerate(plan['schedule']):
                for k,l,p,order in block:
                    a=actors[k,l,p]
                    times={r:sample(r,a[r],l,fixtures[k]) for r in order}
                    print(json.dumps(dict(i=i,case=k,lane=l,placement=p,order=order,time_ns=times)),file=f,flush=True)
                if (i+1)%24==0:print(i+1,'/',EXTRA,flush=True)
    rows=[json.loads(line) for line in path.read_text().splitlines()]
    schedule=[(i,*step) for i,block in enumerate(plan['schedule'])for step in block]
    assert len(rows)==len(schedule)==len(actors)*EXTRA
    out=defaultdict(list)
    for (i,k,l,p,order),row in zip(schedule,rows,strict=True):
        assert (i,k,l,p,order)==tuple(row[j]for j in ('i','case','lane','placement','order'))
        assert ''.join(row['time_ns'])==order and min(row['time_ns'].values())>0
        out[k,l,p].append(row['time_ns'])
    assert all(sorted(Counter(''.join(row) for row in hist).values())==[EXTRA//6]*6 for hist in out.values())
    bound={'plan_sha256':digest(d/'plan.json'),'observations_sha256':digest(path),'actors':{'/'.join(k):v for k,v in actors.items()}}
    if verify:assert read(d/'results.json')==bound
    else:write(d/'results.json',bound)
    return out
if __name__=='__main__':measure(sys.argv[1],False)
