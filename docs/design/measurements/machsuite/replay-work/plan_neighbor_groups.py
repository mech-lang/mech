from pathlib import Path
from recover_workers import read,write,digest
import sys
s,b=sys.argv[1:]
p=read(Path('register-spans-experiment-plan.json'))
p.update(previous=Path(b+'-compiler/commit').read_text().strip(),candidate=Path(s+'-compiler/commit').read_text().strip(),
         changed=['md-grid/'+k for k in ('small','stock','large')],profile=digest(Path(b+'-md-grid-profile/results.json')),
         proof=digest(Path(s+'-proof/emitted.json')),schedule=digest(Path(b+'-neighbor-guard-census.json')),
         hypothesis="Admit two ordered contributions per horizontal SIMD test. Share three vector loads between the two members. A nondecisive comparison causes the single-member loop to reread from the first position, with all original accumulator values.",
         design=p['design'].replace('dominant-paired-loop','first-paired-vector-division'))
assert p['previous'].startswith('155dd33a6b') and p['candidate'].startswith('732cf9c9f5')
a,q=[read(Path(x+'-qualified/qualification.json')) for x in (b,s)]
assert len(a)==len(q)==30
for case in a:
 for form in ('original','decoded'):
  for lane in ('whole','entry'):
   x,y=[z[case][form]['qualified'][lane] for z in (a,q)]
   assert all(x[k]==y[k] for k in ('storage','output_sha256')),case
assert sum(read(Path(s+'-replay/results.json')).values())==162
assert sum(row['after']['cases'] for row in read(Path(s+'-memo-direct/results.json')).values())==64
write(Path(s+'-experiment-plan.json'),p)
print('Original and decoded forms match in all 120 lanes. Recovery and memo outcomes verified.')
