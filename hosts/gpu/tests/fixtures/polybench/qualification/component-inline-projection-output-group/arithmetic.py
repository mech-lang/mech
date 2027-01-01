"""Verify the same numerical body and the eliminated terminal allocation."""
from runpy import run_path
from common import *

native=run_path(str(SCRATCH/'product-entry-competitors/study.py'))
actors=read(HERE/'focused-scope.json')['cases']['gramschmidt']
a,b=(read(HERE/name/'arm/arm.json') for name in ('baseline','candidate'))
physical={}
for form in ('original','decoded'):
    records=[]
    for arm in (a,b):
        case=arm['inventory']['cases']['gramschmidt'][form]
        obj=valid(case['object'])
        meta=read(valid(case['metadata']))
        phases={p['symbol']:{'bytes':p['code_bytes'],'stack':p['stack_bytes'],
                'sha256':hashlib.sha256(native['contents'](obj,'_'+p['symbol'],p['code_bytes'])).hexdigest()}
                for p in meta['numeric_phases']}
        records.append({'object':sha(obj),'phases':phases,'wrapper_bytes':meta['code_bytes'],
                        'wrapper_stack':meta['stack_bytes']})
    assert records[0]['phases'] and records[0]['phases']==records[1]['phases'],(form,records)
    census=[read(HERE/f'allocation-{arm}.json')[form] for arm in ('baseline','candidate')]
    assert census[0]['physical_calls_and_bytes']==[[1,16960]]*2
    assert census[1]['physical_calls_and_bytes']==[[0,0]]*2
    assert census[0]['logical_counts']==census[1]['logical_counts']==[[3,16800,0,0,16800]]*2
    assert census[0]['published_liveout']==census[1]['published_liveout']==actors[form]['liveout']
    for index,key in enumerate(('previous_whole','new_whole')):
        assert census[index]['ordinary_worker']==actors[form][key]
    physical[form]={'previous':records[0],'candidate':records[1],'physical':[x['physical_calls_and_bytes'] for x in census]}
write(HERE/'physical-work.json',physical)
print('Verified the same numerical body and one fewer physical group allocation in both artifact forms.',flush=True)
