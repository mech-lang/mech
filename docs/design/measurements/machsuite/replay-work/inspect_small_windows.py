from collections import Counter
from pathlib import Path
import json,sys,statistics
root=Path(sys.argv[1]+'-matched')
case='stencil2d/small'
plan=json.load(open(root/'plan.json'))
for lane in ['whole','entry']:
    data=[j for j in map(json.loads,open(root/'observations.jsonl')) if j['lane']==lane and j['case']==case]
    assert len(data)==48
    def stats(part):
        assert part
        a,b,c=[statistics.median(x['time_ns'][role] for x in part) for role in 'ABC']
        return dict(parent=round(a/c,4),candidate=round(b/c,4),speedup=round(100*(a/b-1),2),faster=sum(x['time_ns']['A']>x['time_ns']['B'] for x in part),slower=sum(x['time_ns']['A']<x['time_ns']['B'] for x in part))
    print(lane, stats(data))
    for label,part in [('A-first',[x for x in data if x['order'].index('A')<x['order'].index('B')]),('B-first',[x for x in data if x['order'].index('A')>x['order'].index('B')]),('first-half',data[:24]),('second-half',data[24:])]:
        print(label,stats(part))
    for role in 'AB':
        a=plan['actors'][lane][case][role]
        print(role, a['entry_address'],a['output_sha256'], a['binary'])
