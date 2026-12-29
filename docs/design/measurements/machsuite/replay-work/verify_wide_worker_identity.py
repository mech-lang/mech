"""Keep matched campaigns separate and verify transfer of the actual binaries."""
from pathlib import Path
from recover_workers import digest,read,write
import sys
a,b=sys.argv[1:]
def workers(s):
 def plan(k):
  folder=Path(s+'-'+k)
  data=read(folder/'results.json')
  assert digest(folder/'plan.json')==data['plan_sha256']
  return read(folder/'plan.json')
 main=plan('matched')['actors']
 aligned=plan('aligned-arithmetic')['workers']
 for size in ('stock','large'):
  k='stencil3d/'+size
  placed=plan('placement-stencil3d-'+size)['actors']
  for lane in ('entry','whole'):
   sets=[main[lane][k],*(placed[lane+'/'+pos] for pos in ('2e00','2e80')),aligned[lane+'/'+k]['actors']]
   for label,items in zip(('primary','2e00','2e80','loop'),sets):
    for role,actor in items.items():
     executable=Path(actor['path'],actor['binary'])
     assert digest(executable)==actor['binary_sha256']
     yield '/'.join([k,lane,label,role]),dict(sha=digest(executable),entry=actor.get('entry_address'))
old,new=map(lambda s:dict(workers(s)),(a,b))
assert len(old)==len(new)==48 and old.keys()==new.keys()
diff=[k for k in new if new[k]!=old[k]]
print('identical binaries and placements',48-len(diff),'of 48, mismatches',diff[:4])
write(Path(b+'-proof/wide-workers.json'),dict(original=old,verification=new,mismatches=diff))
