from pathlib import Path
from recover_workers import read,write,digest
import sys
s,b=sys.argv[1:]
p=read(Path('register-spans-experiment-plan.json'))
p.update(previous=Path(b+'-compiler/commit').read_text().strip(),candidate=Path(s+'-compiler/commit').read_text().strip(),
         changed=['stencil3d/'+k for k in ('stock','large')],profile=digest(Path(s+'-proof/signed-bounds.json')),
         proof=digest(Path(s+'-proof/emitted.json')),schedule=digest(Path(s+'-proof/compiler.patch')),
         hypothesis="Use the unpublished result tail as packed workspace for complete-row maps once both possible widths have separate nonoverlap proofs. Remove one scratch request and release per call.",
         design=p['design'].replace('dominant-paired-loop','stencil-arithmetic-loop'))
assert p['previous']==Path(b+'-compiler/commit').read_text().strip()
assert b==Path(s+"-parent").read_text().strip()
a,q=[read(Path(x+'-qualified/qualification.json')) for x in (b,s)]
assert len(a)==len(q)==30
for case in a:
 for form in ('original','decoded'):
  for lane in ('whole','entry'):
   x,y=[z[case][form]['qualified'][lane] for z in (a,q)]
   assert x["output_sha256"]==y["output_sha256"]
   if case not in p["changed"]:assert x["storage"]==y["storage"]
   else:
    assert len(x["storage"])==len(y["storage"])>0
    for before,after in zip(x["storage"],y["storage"]):
     old,new=[list(map(int,row.split()[1:]))for row in (before,after)]
     assert old[0]==2 and new[0]==1 and old[1]>new[1] and old[2:4]==new[2:4]==[0,0]
     assert new[4]==new[1] and old[4]==old[1]
assert sum(row["matched"] for row in read(Path(s+"-replay/results.json")).values())==1824
assert sum(row["checks"] for row in read(Path(s+'-direct/results.json')).values())==1008
write(Path(s+'-experiment-plan.json'),p)
print('Original and decoded forms match in all 120 lanes. Recovery and shape checks verified.')
