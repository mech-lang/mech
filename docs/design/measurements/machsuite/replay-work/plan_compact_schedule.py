from pathlib import Path
from recover_workers import read,write,digest
import sys
s,b=sys.argv[1:]
p=read(Path('register-spans-experiment-plan.json'))
p.update(previous=Path(b+'-compiler/commit').read_text().strip(),candidate=Path(s+'-compiler/commit').read_text().strip(),
         changed=['md-grid/'+k for k in ('small','stock','large')],profile=digest(Path(b+'-single-tail-costs.json')),
         proof=digest(Path(s+'-proof/emitted.json')),schedule=digest(Path(s+'-proof/compiler.patch')),
         hypothesis="When adjacent origins share records, remove the one-use tail copy and keep clipped bounds on the rebuild path. Place biased cursor bases inside the selected traversal so that the clip-only spill penalty is avoided. Verify the emitted endpoints, pointer traffic, code size, stack size and arithmetic in every changed object.",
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
assert sum(read(Path(s+'-unused/results.json')).values())==570
assert sum(r['cases'] for r in read(Path(s+'-proof/sparse-counts.json')).values())==596
from expanded_matched_plan import declare
p['design']+=' The first 48 observations per changed layout and boundary plus 144 more interleaved observations are one fixed 192-block sample. All six orders occur 32 times. Use all 192 in each layout, with 4 equally weighted layouts and 10000 paired bootstrap draws. The full primary table retains the 48 common blocks per case.'
p['criterion']+=" The combined change must improve a stock or large boundary under the full 192-block plan. A small worker identical to the prior isolated bounds trial cannot justify selection."
assert all(not r['B']['pointer_reads'] for r in read(Path(s+'-proof/emitted.json')).values())
p['precision_plan']=declare(s,p['changed'])
p['clip_proof']=digest(Path('miss-intervals-proof/emitted.json'))
write(Path(s+'-experiment-plan.json'),p)
print('Original and decoded forms match in all 120 lanes. Recovery and memo outcomes verified.')
