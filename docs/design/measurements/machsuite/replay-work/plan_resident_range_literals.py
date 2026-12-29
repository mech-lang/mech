from pathlib import Path
from recover_workers import read,write,digest
import sys
s,b=sys.argv[1:]
p=read(Path('register-spans-experiment-plan.json'))
p.update(previous=Path(b+'-compiler/commit').read_text().strip(),candidate=Path(s+'-compiler/commit').read_text().strip(),
         changed=['md-grid/'+k for k in ('small','stock','large')],profile=digest(Path(b+'-md-grid-profile/paired-shares.json')),
         proof=digest(Path(s+'-proof/emitted.json')),schedule=digest(Path('consecutive-origins-overlap-census.json')),
         hypothesis="Combine a continuous one-based range traversal with update-local exact SIMD constants. Remove both per-record work and duplicated stack reloads witnessed inside the continuous loop, preserving strict member order.",
         design=p['design'].replace('dominant-paired-loop','first-paired-vector-division'))
assert b==Path(s+'-parent').read_text().strip()
a,q=[read(Path(x+'-qualified/qualification.json')) for x in (b,s)]
assert len(a)==len(q)==30
for case in a:
 for form in ('original','decoded'):
  for lane in ('whole','entry'):
   x,y=[z[case][form]['qualified'][lane] for z in (a,q)]
   assert all(x[k]==y[k] for k in ('storage','output_sha256')),case
assert sum(read(Path(s+'-replay/results.json')).values())==162
assert sum(row['after']['cases'] for row in read(Path(s+'-memo-direct/results.json')).values())==512
write(Path(s+'-experiment-plan.json'),p)
print('Original and decoded forms match in all 120 lanes. Recovery and memo outcomes verified.')
