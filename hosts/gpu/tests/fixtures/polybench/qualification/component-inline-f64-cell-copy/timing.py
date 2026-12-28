"""Fresh ordinary A/B/C timings for the admitted inline copy."""
from common import *

scope=read(HERE/'focused-scope.json')
assert scope['changed']==['durbin']
original,candidate=(read(HERE/f'allocation-{role}.json') for role in ('baseline','candidate'))
for form in ('original','decoded'):
    old,new=(report[form] for report in (original,candidate))
    assert old['physical_calls_and_bytes']==[[1,320],[1,320]]
    assert new['physical_calls_and_bytes']==[[0,0],[0,0]]
    assert old['logical_counts']==new['logical_counts']
    assert old['published_liveout']==new['published_liveout']
    row=scope['actors']['durbin'][form]
    assert row['published_baseline_identity'] and old['ordinary_worker']==row['baseline_whole']
    assert new['ordinary_worker']==row['candidate_whole']
files=('intent.md','measured.patch','runtime-tests.log','allocation-baseline.json','allocation-candidate.json',
       'focused-scope.json','edge-baseline/receipt.json','edge-candidate/receipt.json')
for suffix in ('','-recheck','-confirm-three','-confirm-four'):
    name=HERE.name+suffix
    folder=HERE/'studies'/name
    trial('declare',folder,'--name',name,'--reason',(HERE/'intent.md').read_text().strip(),'--case','durbin',
          *(arg for item in files for arg in ('--evidence',HERE/item)))
    trial('plan-component',folder,'--a',HERE/'baseline/arm/arm.json','--b',HERE/'candidate/arm/arm.json','--c',C_INDEX)
    for stage in ('screen-whole','screen-entry','confirm-whole','confirm-entry'):
        trial('run',folder,'--stage',stage,'--sha256',sha(folder/'plan.json'))
