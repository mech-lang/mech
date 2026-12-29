"""Walk the actual admitted block orders. Expansion is per unchanged fixture, never a compiler input."""
from collections import Counter
from itertools import product
from pathlib import Path
from recover_workers import digest,read,write
out={}
for size in ('small','stock','large'):
 k='md-grid/'+size
 fixture=Path('cases',k,'typed-inputs.json');d=read(fixture)
 xs=d['xs']['values'];counts=d['counts']['values']
 r=len(xs)//len(counts);n=round(len(counts)**(1/3))
 assert n**3==len(counts) and r*len(counts)==len(xs) and max(counts)<=r
 grid={key:range(i*r,i*r+count) for i,(key,count) in enumerate(zip(product(range(n),repeat=3),counts,strict=True))}
 base=read(Path('consecutive-origins-proof/emitted.json'))[k]
 assert digest(fixture)==base['schedule']['fixture_sha256']
 def events(overlap):
  c=Counter()
  for xyz,g in grid.items():
   near=[grid[h] for h in product(*(range(max(0,v-1),min(n,v+2)) for v in xyz)) if grid[h]]
   assert len(near)>1
   pos=0
   while pos<len(g):
    remaining=len(g)-pos
    step=4 if remaining>=4 else 3 if overlap and remaining==3 else min(2,remaining)
    logical=list(g[pos:pos+step])
    assert len(logical)==step
    lanes=logical if step!=3 else logical[:2]+logical[-2:]
    c['groups_'+str(step)]+=1
    c['records']+=len(near)
    c['origins']+=step
    if step==1:
     c['single_records']+=len(near)
     if pos:c['reused_singles']+=1
    for block in near:
     for member in block:
      c['logical_members']+=step
      c['member_visits']+=1
      if step==1:
       c['single_members']+=1
       if pos:c['single_members_after_group']+=1
      else:
       c['horizontal_tests']+=1
       if any(xs[t]==xs[member] for t in lanes):
        c['mixed']+=1
        c['guard_lanes']+=len(lanes)
       else:c['unmixed_'+str(len(lanes))]+=1
    pos+=step
  return c
 a,b=events(False),events(True)
 assert a['origins']==b['origins']==sum(counts) and a['logical_members']==b['logical_members']
 assert a['records']-a['single_records']==base['schedule']['after']['records']
 assert a['horizontal_tests']==base['schedule']['after']['horizontal_tests']==b['horizontal_tests']
 assert a['member_visits']-b['member_visits']==a['single_members']-b['single_members']>0
 assert b['groups_3']==a['reused_singles']-b['reused_singles']
 out[k]=dict(fixture=digest(fixture),object=base['objects']['B'],before=a,after=b)
 print(k,b['groups_3'],'groups of three, records',a['records'],b['records'],'member visits',a['member_visits'],b['member_visits'],'mixed guard lanes',a['guard_lanes'],b['guard_lanes'])
write(Path('consecutive-origins-overlap-census.json'),out)
