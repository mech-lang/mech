"""Fresh complete-call and compiled-entry measurements of the projected output group."""
from common import *

scope=read(HERE/'focused-scope.json')
assert scope['changed']==['gramschmidt']
replay=read(HERE/'gram-replay/receipt.json')
for form in ('original','decoded'):
    for storage in ('ordinary','bounded','denied'):
        old,new=(replay[f'{arm}/{form}/{storage}'] for arm in 'AB')
        assert old['observable_sha256']==new['observable_sha256']
        assert old['exact_object_sha256']==scope['cases']['gramschmidt'][form]['previous_object']
        assert new['exact_object_sha256']==scope['cases']['gramschmidt'][form]['new_object']
files=('intent.md','measured.patch','focused-scope.json','focused-baseline-relinks.json','physical-work.json','runtime-tests.log','allocation-baseline.json','allocation-candidate.json',
       'gram-replay/receipt.json')
for suffix in ('','-recheck','-confirm-three','-confirm-four'):
    name=HERE.name+suffix
    folder=HERE/'studies'/name
    trial('declare',folder,'--name',name,'--reason',(HERE/'intent.md').read_text().strip(),'--case','gramschmidt',
          *(flag for item in files for flag in ('--evidence',HERE/item)))
    trial('plan-component',folder,'--a',HERE/'baseline/arm/arm.json','--b',HERE/'candidate/arm/arm.json','--c',C_INDEX)
    for stage in ('screen-whole','screen-entry','confirm-whole','confirm-entry'):
        trial('run',folder,'--stage',stage,'--sha256',sha(folder/'plan.json'))
