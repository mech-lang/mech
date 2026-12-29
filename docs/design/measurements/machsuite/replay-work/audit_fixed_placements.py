"""Audit the two preselected diagnostic offsets separately from the primary comparison."""
from pathlib import Path
from statistics import median
from collections import Counter
from recover_workers import read,digest,write
import sys,json
s=sys.argv[1]
audit={}
for size in sys.argv[2:] or ('small','stock','large'):
    root=Path(s+'-placement-'+size)
    matched=Path(s+'-matched')
    timings=read(root/'results.json')
    plan=read(root/'plan.json')
    assert plan['diagnostic_of_sha256']==digest(matched/'results.json') and digest(root/'plan.json')==timings['plan_sha256']
    assert plan['blocks']==48 and timings['observations_sha256']==digest(root/'observations.jsonl')
    rows=[json.loads(line) for line in (root/'observations.jsonl').read_text().splitlines()]
    assert len(rows)==192
    positions=read(Path(s+'-placement-census.json'))
    for lane in ('entry','whole'):
        speeds=[]
        for pad in ['main','2e00','2e80']:
            case=positions[size+'/'+lane+'/'+pad]
            assert len(set(case['leaf'].values()))==1
            point=case['point']
            if pad!='main':
                assert point==timings[lane]['placement'][pad]
                selected=[x for x in rows if x['boundary']==lane and x['placement']==int(pad,16)]
                assert [x['block'] for x in selected]==list(range(48))
                assert sorted(Counter(''.join(x['order']) for x in selected).values())==[8]*6
                times=[median(x['time_ns'][role] for x in selected) for role in 'ABC']
                assert [point[k]['ratio'] for k in ('baseline','candidate','speedup')]==[times[0]/times[2],times[1]/times[2],times[0]/times[1]]
            speeds.append(tuple(round(100*(n-1),1) for n in [point['speedup']['ratio'],*point['speedup']['ci95']]))
        print(size,lane,speeds)
        audit[size+'/'+lane]=speeds
write(Path(s+'-diagnostic-audit.json'),audit)
