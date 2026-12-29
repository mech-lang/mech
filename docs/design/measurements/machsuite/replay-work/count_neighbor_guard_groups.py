"""Count reached guards and coordinate reads for pairs of independent fixed origins."""
from itertools import product
from pathlib import Path
from recover_workers import read,write,digest
import sys
stem=sys.argv[1]
report={}
for size in ('small','stock','large'):
 case='md-grid/'+size
 fixture=Path('cases',case,'typed-inputs.json')
 d=read(fixture); c=d["counts"]["values"]; xs=d["xs"]["values"]
 s=round(len(c)**(1/3));r=len(xs)//len(c)
 assert s**3==len(c) and max(c)<=r and len(xs)==len(c)*r
 g={xyz:range(i*r,i*r+n) for i,(xyz,n) in enumerate(zip(product(range(s),repeat=3),c,strict=True))}
 pairs=ordinary=unsafe=all_terms=nonempty=tail=0
 for key,span in g.items():
  neighbors=[g[cell] for cell in product(*(range(max(0,x-1),min(x+2,s)) for x in key)) if g[cell]]
  if len(neighbors)<=1: continue
  for a,b in zip(span[::2],span[1::2]):
   for shr in neighbors:
    n=len(shr); nonempty+=1;all_terms+=n
    p=0
    while p+1<n:
     if any(xs[t] == xs[h] for t in (a,b) for h in shr[p:p+2]):
      unsafe+=1;break
     p+=2;pairs+=1
    else: tail+=n-p
    ordinary+=n-p
 assert 2*pairs+ordinary==all_terms
 report[case]=dict(fixture_sha256=digest(fixture),object_sha256=digest(Path(stem+'-qualified',case,'original/entry.o')),
  record_visits=nonempty,guarded_pairs=pairs,unresolved_probes=unsafe,unpaired_members=ordinary,single_tails=tail,
  old_transfers=all_terms,new_transfers=pairs+ordinary+unsafe,old_loads=3*all_terms,new_loads=3*(pairs+ordinary+unsafe),
  extra_read_bytes=unsafe*48)
 print(case,all_terms,'→',pairs+ordinary+unsafe,'predicate transfers')
write(Path(stem+'-neighbor-guard-census.json'),report)
