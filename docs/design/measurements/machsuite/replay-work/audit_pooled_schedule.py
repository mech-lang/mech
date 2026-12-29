"""Check all controlled ratios from the raw paired observations and the untouched cases."""
import collections,itertools,json,math,statistics,sys
from pathlib import Path
from recover_workers import read,digest,write
s=sys.argv[1]
p=Path(s+'-precision')
plans=read(p/'plan.json')
expected_cases=set(plans['cases'])
result=read(Path(s+'-all-layouts.json'))
assert set(result)=={k+'/'+lane for k in expected_cases for lane in ('whole','entry')}
assert plans['counts']==[48,144]
def body(folder):
    path=folder/'observations.jsonl'
    metadata=read(folder/'results.json')
    assert metadata['plan_sha256']==digest(folder/'plan.json')
    assert digest(path)==metadata.get('observation_sha256',metadata.get('observations_sha256'))
    return [json.loads(x)for x in path.read_text().splitlines()]
rows=collections.defaultdict(list)
for v in body(Path(s+'-matched')):
    if v['case'] in expected_cases:
        rows[v['case'],v['lane'],'root'].append(v['time_ns'])
for k in sorted(expected_cases):
    for v in body(Path(s+'-placement-'+k.replace('/','-'))):
        rows[k,v['boundary'],format(v['placement'],'x')].append(v['time_ns'])
for v in body(Path(s+'-aligned-arithmetic')):
    rows[v['case'],v['lane'],'divide'].append(v['time_ns'])
assert all(len(c)==48 for c in rows.values()) and len(rows)==8*len(expected_cases)
more=body(p)
assert len(more)==144*len(rows)
for v in more:
    rows[v['case'],v['lane'],v['placement']].append(v['time_ns'])
assert all(len(c)==192 for c in rows.values()) and len(rows)==8*len(expected_cases)
orders={''.join(c):32 for c in itertools.permutations('ABC')}
assert all(dict(collections.Counter(''.join(r)for r in c))==orders for c in rows.values())
out={}
for case in sorted(expected_cases):
    for lane in ('whole','entry'):
        row=result[case+'/'+lane]
        observed={}
        for role in ('A','B'):
            ratios=[]
            for placement in ('root','2e00','2e80','divide'):
                same=rows[case,lane,placement]
                ratios.append(statistics.median(v[role] for v in same)/statistics.median(v['C'] for v in same))
            ratio=math.prod(ratios)**0.25
            assert math.isclose(ratio,row['mech_c'][{'A':'baseline','B':'candidate'}[role]]['ratio'],rel_tol=1e-12)
            observed[role]=dict(by_layout=ratios,pooled=ratio)
        gain=observed['A']['pooled']/observed['B']['pooled']
        assert math.isclose(gain,row['ratio'],rel_tol=1e-12)
        out[case+'/'+lane]=dict(placements=observed,effect=gain)
other=read(Path(s+'-matched/plan.json'))['actors']
assert all((v['A']['binary_sha256']!=v['B']['binary_sha256'])==(k in expected_cases) for lane in ('whole','entry') for k,v in other[lane].items())
m=len(rows)*192
print(m,'controlled triplets,',m+96*(30-len(expected_cases)),'total, every prior/current matched ratio agrees')
write(Path(s+'-proof/independent-ratios.json'),dict(checked=m,measures=out,layouts_sha256=digest(Path(s+'-all-layouts.json'))))
