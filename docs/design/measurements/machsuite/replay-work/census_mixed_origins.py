"""Count the original conditional comparisons and arithmetic arms on ambiguous groups."""
from collections import Counter
from itertools import product
from pathlib import Path
from recover_workers import digest,read,write
def count(case):
 fixture=Path('cases',case,'typed-inputs.json')
 d=read(fixture)
 ref=read(Path('continuous-ranges-proof/emitted.json'))[case]['schedule']
 assert digest(fixture)==ref['fixture']
 counts=d['counts']['values']
 xs,ys,zs=[d[k]['values'] for k in ('xs','ys','zs')]
 assert len(xs)==len(ys)==len(zs)
 n=round(len(counts)**(1/3));r=len(xs)//len(counts)
 assert n**3==len(counts) and len(xs)==len(counts)*r and max(counts)<=r
 grid={key:range(i*r,i*r+count) for i,(key,count) in enumerate(zip(product(range(n),repeat=3),counts,strict=True))}
 c=Counter()
 for xyz,g in grid.items():
  near=[grid[h] for h in product(*(range(max(0,v-1),min(n,v+2)) for v in xyz)) if grid[h]]
  assert len(near)>1
  for pos in range(0,len(g)-1,4):
   logical=list(g[pos:pos+4]);lanes=logical if len(logical)!=3 else logical[:2]+logical[-2:]
   for h in near:
    for m in h:
     if not any(xs[t]==xs[m] for t in lanes):continue
     c['mixed']+=1
     c['guard_lanes']+=len(lanes)
     for i in range(0,len(lanes),2):
      pair=lanes[i:i+2]
      active=0
      for t in pair:
       for v in (xs,ys,zs):
        c['old_comparisons']+=1
        if v[t]!=v[m]:
         active+=1
         break
      c['old_scalar_updates']+=active
      c['pairs_with_'+str(active)]+=1
      c['old_update_tests']+=2
      c['first_decides_both']+=int(all(xs[t]!=xs[m] for t in pair))
      c['new_vector_updates']+=int(active>0)
      c['new_vector_comparisons']+=3
 for k in ('mixed','guard_lanes'):
  assert c[k]==ref['after'][k]
 return c
if __name__=='__main__':
 for size in ('small','stock','large'):
  print(size,dict(count('md-grid/'+size)))
