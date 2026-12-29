from report_matched_iteration import NAMES,LANES,verified,geomean,KEYS
from pathlib import Path
import json,sys
stem=sys.argv[1]
sel=Path(stem+'-selection.json')
groups=[]
for label,tail,n in [('Optimization','matched',30),('Frozen holdout','holdout-matched',9)]:
    src=verified(Path(stem+'-'+tail),sel,n==9)
    rows=[]
    prev=src['baseline'][:10]
    new=src['candidate'][:10]
    for key in src['whole']['cases']:
        name,_,size=key.partition('/')
        row=dict(name=NAMES[name],size=size or 'stock')
        for lane in LANES:
            record=src[lane]['cases'][key]
            row[lane]=[record[k]['ratio'] for k in KEYS]+record['candidate']['ci95']+record['speedup']['ci95']
        rows.append(row)
    assert len(rows)==n
    mean=dict(name='Geometric mean',count=n)
    for lane in LANES:
        mean[lane]=[geomean(r[lane][i] for r in rows) for i in range(3)]+[sum(r[lane][4]<1 for r in rows)]
    groups.append(dict(title=label,rows=rows,mean=mean))
print(json.dumps(dict(prev=prev,next=new,groups=groups),separators=(',',':'),ensure_ascii=False))
