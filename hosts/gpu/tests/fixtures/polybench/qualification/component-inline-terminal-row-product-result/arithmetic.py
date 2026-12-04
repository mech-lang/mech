"""Verify that removing the terminal allocation leaves the entire math body identical."""
from runpy import run_path
from common import *

native=run_path(str(SCRATCH/'product-entry-competitors/study.py'))
actors=read(HERE/'focused-scope.json')['cases']['2mm']
a,b=(read(HERE/name/'arm/arm.json') for name in ('baseline','candidate'))
physical={}
for form in ('original','decoded'):
    records = []
    for arm in (a,b):
        case=arm['inventory']['cases']['2mm'][form]
        obj=valid(case['object'])
        meta=read(valid(case['metadata']))['automatic_matrix_storage']
        math=meta['arithmetic']
        code=native['contents'](obj,'_'+math['symbol'],math['code_bytes'])
        records.append({'object':sha(obj),'arithmetic':math,'arithmetic_sha256':hashlib.sha256(code).hexdigest(),
                        'ordinary_entry':meta['ordinary_entry'],'direct_entry':meta['direct_entry']})
    assert records[0]['arithmetic']==records[1]['arithmetic'],(form,records)
    assert records[0]['arithmetic_sha256']==records[1]['arithmetic_sha256'],(form,records)
    census= [read(HERE/f'allocation-{arm}.json')[form] for arm in ('baseline','candidate')]
    assert census[0]['physical_calls_and_bytes']==[[1,3072],[1,3072]]
    assert census[1]['physical_calls_and_bytes']==[[0,0],[0,0]]
    assert census[0]['logical_counts']==census[1]['logical_counts']==[[1,3072,0,0,3072]]*2
    assert census[0]['published_liveout']==census[1]['published_liveout']==actors[form]['liveout']
    for role,index,key in (('A',0,'previous_whole'),('B',1,'new_whole')):
        assert census[index]['ordinary_worker']==actors[form][key]
    physical[form]={'previous':records[0],'candidate':records[1],'physical':[x['physical_calls_and_bytes'] for x in census]}
write(HERE/'physical-work.json',physical)
print('Verified identical numerical code and one fewer physical 3,072-byte allocation in both artifact forms.',flush=True)
