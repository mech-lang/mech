from pathlib import Path
from recover_workers import read,write,digest
import sys
s,b=sys.argv[1:]
p=read(Path('register-spans-experiment-plan.json'))
p.update(previous=Path(b+'-compiler/commit').read_text().strip(),candidate=Path(s+'-compiler/commit').read_text().strip(),
         changed=['stencil3d/'+k for k in ('small','stock','large')],profile=digest(Path(s+'-proof/signed-bounds.json')),
         proof=digest(Path(s+'-proof/emitted.json')),schedule=digest(Path(s+'-proof/compiler.patch')),
         hypothesis="Read each adjoining packed source row once per slab. Reuse it for proved vertical taps and exact horizontal extracts. Preserve the checked scan, each multiplication, copied edges, and output storage.",
         design=p['design'].replace('dominant-paired-loop','stencil-arithmetic-loop'))
assert p['previous']==Path(b+'-compiler/commit').read_text().strip()
assert b==Path(s+"-parent").read_text().strip()
a,q=[read(Path(x+'-qualified/qualification.json')) for x in (b,s)]
assert len(a)==len(q)==30
for case in a:
 for form in ('original','decoded'):
  for lane in ('whole','entry'):
   x,y=[z[case][form]['qualified'][lane] for z in (a,q)]
   assert all(x[k]==y[k] for k in ('storage','output_sha256')),case
assert sum(read(Path(s+'-replay/results.json')).values())==1832
assert sum(row["checks"] for row in read(Path(s+'-direct/results.json')).values())==1008
write(Path(s+'-experiment-plan.json'),p)
print('Original and decoded forms match in all 120 lanes. Recovery and shape checks verified.')
