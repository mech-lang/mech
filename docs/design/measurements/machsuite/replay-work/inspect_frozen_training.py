"""Disjoint attribution by innermost backward branch, with separate no-loop buckets."""
from pathlib import Path
from collections import Counter
from recover_workers import read,write
import re,sys
path=Path(sys.argv[1]+'-strict-profile')
data=read(path/'summary.json')
out={}
for side,raw in read(path/'maps.json').items():
    mapping={int(k):v for k,v in raw.items()}
    offsets={v[3]:k for k,v in mapping.items()}
    loops=[]
    for pc,(name,op,args,absolute) in mapping.items():
        if not op.startswith('b.') and op not in ('b','cbnz','cbz','tbz','tbnz'):continue
        dst=re.search(r'(0x[a-f0-9]+)(?:\s|$)',args.split('<')[0])
        if not dst:continue
        start=offsets.get(int(dst[1],16),pc+4)
        if start<pc and mapping[start][0]==name:
            loops.append((pc-start,start,pc))
    loops.sort()
    aggregate={}
    for period,record in data['periods'].items():
        z=record[side]
        parts=Counter()
        for k,v in z['pcs'].items():
            pc=int(k)
            tag=next(((a,b) for size,a,b in loops if a<=pc<=b),(-1,-1))
            parts[mapping[pc][0],*tag]+=v
        total=z['samples']
        assert sum(parts.values())<=total
        for (name,a,b),v in parts.items():
            key=(name,a,b)
            aggregate.setdefault(key,{p:0 for p in data['periods']})[period]=round(100*v/total,2)
    ranked=[]
    for (name,a,b),rank in sorted(aggregate.items(),key=lambda t:-sum(t[1].values())):
        body=[(op,args) for i,(_,op,args,_) in mapping.items() if a<=i<=b]
        counts=Counter(op for op,args in body)
        item=dict(routine=name,start=a,end=b,shares=rank,operations=counts,stack=sum('[sp' in args for op,args in body))
        ranked.append(item)
    out[side]=ranked
    print(side)
    for r in ranked[:10]:
        print(r['routine'][:34],hex(r['start']),hex(r['end']),list(r['shares'].values()),{op:n for op,n in r['operations'].items() if op.startswith(('fadd','fmul','fdiv','fsub','fsqrt','fcmp','fmla'))})
write(path/'hot-regions.json',out)
