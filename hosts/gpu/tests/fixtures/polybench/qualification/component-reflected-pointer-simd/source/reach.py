"""Count exact reached paired updates, ordered dots and coefficient divisions."""
from collections import Counter
import runpy
from common import *

probe=runpy.run_path(str(SCRATCH/'row-run-projection-suite/count-native.py'))
records={role:read(path) for role,path in [('A',BASE),('B',HERE/'qualified/arm/arm.json')]}
result={}
for role, arm in records.items():
    bodies={
        'A': {'scalar_pairs':(0x6d0,13), 'dot_pairs':(0x184,11), 'coefficient_divisions':(0x674,1), 'scalar_header':(0x68c,2)},
        'B': {'scalar_pairs':(0x734,13), 'vector_groups':(0x6b8,14), 'dot_pairs':(0x184,11), 'coefficient_divisions':(0x674,1), 'scalar_header':(0x6f4,2)},
    }[role]
    expected={'A':{'scalar_pairs':380,'scalar_header':419},'B':{'scalar_pairs':20,'vector_groups':180,'scalar_header':59}}[role]
    expected.update({'dot_pairs':380,'coefficient_divisions':39})
    result[role]={}
    for form in ('original','decoded'):
        desc=arm['inventory']['cases']['durbin'][form]
        obj=valid(desc['object'])
        meta=read(valid(desc['metadata']))
        phase,=meta['numeric_phases']
        disassembly=probe['disassemble'](obj)
        sites={at:name for name,(at,_) in bodies.items()}
        instructions={name:[disassembly[at] for at in range(start,start+size*4,4)]
                      for name,(start,size) in bodies.items()}
        assert instructions['scalar_pairs'][-1]['op']=='b'
        assert instructions['dot_pairs'][-1]['op']=='cbnz'
        assert instructions['coefficient_divisions'][0]['op']=='fdiv'
        if role=='B':
            vector=instructions['vector_groups']
            assert [op['op'] for op in vector]==['ldr','ldr','ext.16b','fmul.2d','fadd.2d','str',
                    'ext.16b','fmul.2d','fadd.2d','str','sub','add','sub','cbnz']
            assert all(mul['args'].endswith('[0]') for mul in vector if mul['op']=='fmul.2d')
        trace=probe['run_counts'](obj.parent,HERE/'probes'/role/form,phase['symbol'],sites)
        counts=Counter({site['group']:site['hits_per_call'] for site in trace['sites']})
        assert counts==expected,(role,form,counts)
        instrs=counts['scalar_header']*2+counts['scalar_pairs']*13+counts.get('vector_groups',0)*14
        result[role][form]={'body_counts':dict(counts),'instructions':instructions,'pair_loop_instructions':instrs,
            'object_sha256':trace['object_sha256'],'liveout_sha256':trace['full_output_sha256'],
            'stack_bytes':phase['stack_bytes'],'phase_bytes':phase['code_bytes']}
        print(role,form,dict(counts),instrs,flush=True)
    assert result[role]['original']==result[role]['decoded']
assert result['A']['original']['liveout_sha256']==result['B']['original']['liveout_sha256']
assert result['A']['original']['stack_bytes']==result['B']['original']['stack_bytes']
write(HERE/'reflected-work.json',result)
