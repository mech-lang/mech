"""Audit a confirmation and the first measurement of the same workers. Keep both."""
from pathlib import Path
from random import Random
from statistics import median
from recover_workers import read,digest,write
from time_recovered_matrix import geomean
from audit_shared_right_lane_products import observations
import json

base='grouped-neighbor-loads'
stem='direct-neighbor-groups'
case='md-grid/small'
def layouts(s,lane):
    primary=Path(s+'-matched')
    fixed=Path(s+'-placement-md-grid-small')
    aligned=Path(s+'-aligned-arithmetic')
    main,alt,tight=[read(k/'plan.json') for k in (primary,fixed,aligned)]
    rows=observations(primary,main)
    others=observations(fixed,alt,placement=True)
    last=[json.loads(line) for line in (aligned/'observations.jsonl').read_text().splitlines()]
    out=[]
    for layout,actors,data in [
        ('primary',main['actors'][lane][case],rows[lane,case]),
        *[(key,alt['actors'][lane+'/'+key],others[lane,int(key,16)]) for key in ('2e00','2e80')],
        ('division',tight['workers'][lane+'/'+case]['actors'],[r['time_ns'] for r in last if r['case']==case and r['lane']==lane])
    ]:
        assert len(data)==48
        hashes={role:actor['binary_sha256'] for role,actor in actors.items()}
        assert all(digest(Path(a['path'],a['binary']))==hashes[role] for role,a in actors.items())
        out.append(dict(layout=layout,hashes=hashes,data=data))
    return out
stats={}
rnd=Random(211805)
for lane in ('whole','entry'):
    a,b=[layouts(s,lane) for s in (base,stem)]
    exact=all(r['hashes']==t['hashes'] for r,t in zip(a,b,strict=True))
    stats[lane]=dict(identical=exact,earlier=[r['hashes'] for r in a],fresh=[r['hashes'] for r in b])
    print(lane,'same workers',exact,flush=True)
    if not exact:continue
    groups=[r['data'] for r in a+b]
    def ratio(n,d):
        def summarize(arms):
            return geomean(median(row[n] for row in group)/median(row[d] for row in group) for group in arms)
        ratios=sorted(summarize([rnd.choices(group,k=48) for group in groups]) for _ in range(10000))
        return dict(ratio=summarize(groups),ci95=[ratios[250],ratios[9749]])
    for label,num,den in [('baseline','A','C'),('candidate','B','C'),('speedup','A','B')]:
        stats[lane][label]=ratio(num,den)
        print(label,stats[lane][label],flush=True)
write(Path(stem+'-proof/identical-worker-sensitivity.json'),stats)
