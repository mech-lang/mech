"""Compare event counts derived from the actual clipped records and borrowed inputs."""
from itertools import product
from pathlib import Path
from collections import Counter
from recover_workers import read,write,digest
import sys
stem=sys.argv[1]
report={}
for size in ("small","stock","large"):
 case='md-grid/'+size
 fixture=Path('cases',case,'typed-inputs.json')
 d=read(fixture); c=d["counts"]["values"]; xs=d["xs"]["values"]
 s=round(len(c)**(1/3));r=len(xs)//len(c)
 assert s**3==len(c) and max(c)<=r and len(xs)==len(c)*r
 g={xyz:range(i*r,i*r+n) for i,(xyz,n) in enumerate(zip(product(range(s),repeat=3),c,strict=True))}
 def events(group):
  facts=Counter()
  for key,span in g.items():
   neighbors=[g[cell] for cell in product(*(range(max(0,x-1),min(x+2,s)) for x in key)) if g[cell]]
   if len(neighbors)<=1: continue
   lo=0
   while lo+1<len(span):
    width=group if lo+group<=len(span) else 2
    origins=span[lo:lo+width]
    lo+=width
    facts['groups_'+str(width)]+=1
    facts['origins']+=width
    facts['records']+=len(neighbors)
    for block in neighbors:
     for h in block:
      facts['horizontal_tests']+=1
      facts['scalar_loads']+=3
      facts['lanes']+=width
      if any(xs[t]==xs[h] for t in origins):
       facts['mixed']+=1
       facts['lanes_requiring_full_guard']+=width
      else:facts['unmixed_'+str(width)]+=1
  return facts
 old,new=events(2),events(4)
 assert old['lanes']==new['lanes'] and old['origins']==new['origins']
 assert old['horizontal_tests']==read(Path('register-spans-neighbor-guard-census.json'))[case]['old_transfers']
 report[case]=dict(fixture_sha256=digest(fixture),object_sha256=digest(Path(stem+'-qualified',case,'original/entry.o')),before=old,after=new)
 print(case,'horizontal tests',old['horizontal_tests'],new['horizontal_tests'],'scalar lanes',old['lanes_requiring_full_guard'],new['lanes_requiring_full_guard'])
write(Path(stem+'-origin-width-census.json'),report)
