from statistics import median
from pathlib import Path
import sys,json
s=sys.argv[1]
r=Path(s+'-matched')
obs=[json.loads(t) for t in (r/'observations.jsonl').read_text().splitlines()]
for case in ('ellpack/small','ellpack/stock','ellpack/large'):
 for lane in ('entry','whole'):
    rows=[x for x in obs if x['case']==case and x['lane']==lane]
    assert len(rows)==48
    def summarize(rows):
        a,b,c=[median(x['time_ns'][role] for x in rows) for role in 'ABC']
        return round(a/b,2)
    print(case,lane,'12-block speedups',[summarize(rows[k:k+12]) for k in range(0,48,12)],'A before/after B',[summarize([x for x in rows if (x['order'].index('A')<x['order'].index('B'))==before]) for before in [True,False]],'faster pairs',sum(x['time_ns']['A']>x['time_ns']['B'] for x in rows))
