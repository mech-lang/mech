"""Freeze the trial after independent native executions and emitted code verification."""
from pathlib import Path
from recover_workers import read,write,digest
import sys
s,b=sys.argv[1:]
p=read(Path('register-spans-experiment-plan.json'))
p.update(previous=Path(b+'-compiler/commit').read_text().strip(),candidate=Path(s+'-compiler/commit').read_text().strip(),
         changed=['merge/'+k for k in ('small','stock','large')],profile=digest(Path('register-spans-merge-profile/four-range-census.json')),
         proof=digest(Path(s+'-proof/emitted.json')),schedule=digest(Path(s+'-proof/compiler.patch')),
         hypothesis="Using the range boundary proof for two more complete regions permits two more independent load and cursor chains. Share one progress update and branch across four results. Every original selection, order, mirror write and checked partial-span fallback stays in effect.",
         design=p['design'].replace('dominant-paired-loop','dominant selection loop (two to four ranges)'))
assert b==Path(s+"-parent").read_text().strip()
a,q=[read(Path(x+'-qualified/qualification.json')) for x in (b,s)]
assert len(a)==len(q)==30
for case in a:
 for form in ('original','decoded'):
  for lane in ('whole','entry'):
   x,y=[z[case][form]['qualified'][lane] for z in (a,q)]
   assert all(x[k]==y[k] for k in ('storage','output_sha256')),case
assert sum(len(r) for r in read(Path(s+'-replay/results.json')).values())==48
assert sum(read(Path(s+'-direct/results.json')).values())==21120
write(Path(s+'-experiment-plan.json'),p)
print('Original and decoded forms match in all 120 lanes. Recovery and reference checks verified.')
