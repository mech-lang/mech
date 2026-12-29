from pathlib import Path
from recover_workers import read,write,digest
import sys
s,b=sys.argv[1:]
p=read(Path('register-spans-experiment-plan.json'))
p.update(previous=Path(b+'-compiler/commit').read_text().strip(),candidate=Path(s+'-compiler/commit').read_text().strip(),
         changed=['md-grid/'+k for k in ('small','stock','large')],profile=digest(Path(b+'-matched/results.json')),
         proof=digest(Path(s+'-proof/emitted.json')),schedule=digest(Path(s+'-proof/compiler.patch')),
         hypothesis="Replace equivalent fixed reads of a shared one-based index with one test against the admitted minimum length. Fold this into the existing schedule admission and remove the repeated guard branches. Preserve the checked fallback for every failure.",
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
limits=read(Path(s+'-index-limits/results.json'))
assert len(limits)==2 and all(x['after']['cases']==396 and x['after']['outcomes']==x['before']['outcomes'] for x in limits.values())
p['fixed_limits']=digest(Path(s+'-index-limits/results.json'))
from expanded_matched_plan import declare
p['design']+=' The first 48 observations per changed layout and boundary plus 144 more interleaved observations are one fixed 192-block sample. All six orders occur 32 times. Use all 192 in each layout, with 4 equally weighted layouts and 10000 paired bootstrap draws. The full primary table retains the 48 common blocks per case.'
p['criterion']+=" Require a supported matched gain on at least one affected boundary. Diagnose any supported regressions with machine evidence. Distinguish the two full programs from the four controlled placements. Verify the common predicate and all ordinary failure paths."
assert len(read(Path(s+'-proof/frozen-source-audit.json')))==30
assert all(r['A']['fixed_branches']==3 and r['B']['fixed_branches']==0 for r in read(Path(s+'-proof/emitted.json')).values())
p['precision_plan']=declare(s,p['changed'])
p['clip_proof']=digest(Path(b+'-proof/emitted.json'))
write(Path(s+'-experiment-plan.json'),p)
print('Original and decoded forms match in all 120 lanes. Recovery and memo outcomes verified.')
