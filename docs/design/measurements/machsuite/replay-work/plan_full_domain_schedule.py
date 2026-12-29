from pathlib import Path
from recover_workers import read,write,digest
import sys
s,b=sys.argv[1:]
p=read(Path('register-spans-experiment-plan.json'))
p.update(previous=Path(b+'-compiler/commit').read_text().strip(),candidate=Path(s+'-compiler/commit').read_text().strip(),
         changed=['md-grid/'+k for k in ('small',)],profile=digest(Path(b+'-all-layouts.json')),
         proof=digest(Path(s+'-proof/emitted.json')),schedule=digest(Path(s+'-proof/compiler.patch')),
         hypothesis="Keep shared interval bounds and stream addresses when the counted schedule can cover the full domain. Recover the former small object and both linked executables while retaining every strict subspan gain, with unchanged programs and outputs.",
         design=p['design'].replace('dominant-paired-loop','first-paired-vector-division'))
assert b==Path(s+'-parent').read_text().strip()
a,q=[read(Path(x+'-qualified/qualification.json')) for x in (b,s)]
assert len(a)==len(q)==30
history=read(Path('schedule-admission-qualified/qualification.json'))
assert b=='compact-schedule' and p['changed']==['md-grid/small']
expected={}
for case in a:
 expected[case]={}
 expected_root=history if case in p['changed'] else a
 for form in ('original','decoded'):
  target=expected_root[case][form]
  assert q[case][form]['object_sha256']==target['object_sha256']
  expected[case][form]={'object':target['object_sha256']}
  for lane in ('whole','entry'):
   key='binary_sha256'
   assert q[case][form]['qualified'][lane][key]==target['qualified'][lane][key],(case,form,lane)
   expected[case][form][lane]=target['qualified'][lane][key]
   x,y=[z[case][form]['qualified'][lane] for z in (a,q)]
   assert all(x[k]==y[k] for k in ('storage','output_sha256')),case
assert sum(read(Path(s+'-replay/results.json')).values())==162
assert sum(row['after']['cases'] for row in read(Path(s+'-memo-direct/results.json')).values())==512
assert sum(read(Path(s+'-unused/results.json')).values())==570
assert sum(r['cases'] for r in read(Path(s+'-proof/sparse-counts.json')).values())==596
write(Path(s+'-proof/expected.json'),expected)
p['expected']=digest(Path(s+'-proof/expected.json'))
from expanded_matched_plan import declare
p['design']+=' The first 48 observations per changed layout and boundary plus 144 more interleaved observations are one fixed 192-block sample. All six orders occur 32 times. Use all 192 in each layout, with 4 equally weighted layouts and 10000 paired bootstrap draws. The full primary table retains the 48 common blocks per case.'
p['criterion']+=" The prior matched complete-call interval supported a loss. Select only if the previous full-domain object is restored, both strict-subspan objects are unchanged and no loss is supported in the prespecified 192-block four-layout comparison. Credit a speed gain only if its paired lower bound exceeds one."
assert all(not r['B']['pointer_reads'] for r in read(Path(s+'-proof/emitted.json')).values())
p['precision_plan']=declare(s,p['changed'])
p['clip_proof']=digest(Path('compact-schedule-proof/emitted.json'))
write(Path(s+'-experiment-plan.json'),p)
print('Original and decoded forms match in all 120 lanes. Recovery and memo outcomes verified.')
