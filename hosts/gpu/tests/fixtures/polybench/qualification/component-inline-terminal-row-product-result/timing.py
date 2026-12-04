"""Fresh complete-call and compiled-entry measurements of the two-width loop."""
from common import *

scope=read(HERE/'focused-scope.json')
assert scope['changed']==['2mm']
for form in ('original','decoded'):
    old,new=(read(HERE/f'edge-{arm}/qualification.json')['2mm'][form] for arm in ('baseline','candidate'))
    assert old['checks']==new['checks']
    assert old['object_sha256']==scope['cases']['2mm'][form]['previous_object']
    assert new['object_sha256']==scope['cases']['2mm'][form]['new_object']
files=('intent.md','measured.patch','focused-scope.json','physical-work.json','runtime-tests.log','allocation-baseline.json','allocation-candidate.json',
       'edge-baseline/qualification.json','edge-candidate/qualification.json')
for suffix in ('','-recheck','-confirm-three','-confirm-four'):
    name=HERE.name+suffix
    folder=HERE/'studies'/name
    trial('declare',folder,'--name',name,'--reason',(HERE/'intent.md').read_text().strip(),'--case','2mm',
          *(flag for item in files for flag in ('--evidence',HERE/item)))
    trial('plan-component',folder,'--a',HERE/'baseline/arm/arm.json','--b',HERE/'candidate/arm/arm.json','--c',C_INDEX)
    for stage in ('screen-whole','screen-entry','confirm-whole','confirm-entry'):
        trial('run',folder,'--stage',stage,'--sha256',sha(folder/'plan.json'))
