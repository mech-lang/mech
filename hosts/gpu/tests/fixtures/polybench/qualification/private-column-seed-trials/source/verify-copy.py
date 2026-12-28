"""Check linked ordinary outputs and reached copy counts on the measured input."""
from common import BASE, FIXTURE, HERE, read, sha, valid, write
import re
import subprocess

inputs=next(row['inputs'] for row in read(FIXTURE/'cases.json')['cases'] if row['name']=='gramschmidt')
height,width=inputs['Q']['shape']
q_bytes=height*width*8
assert inputs['n']['u64']==width
arms={'A':read(BASE),'B':read(HERE/'qualified/arm/arm.json')}
scored={}
for form in ('original','decoded'):
    both={}
    instructions={}
    work={}
    for role,arm in arms.items():
        obj=valid(arm['inventory']['cases']['gramschmidt'][form]['object'])
        [phase]=read(obj.with_suffix('.metadata.json'))['numeric_phases']
        symbol=phase['symbol']
        assembly=subprocess.check_output(['otool','-tvV','-p','_'+symbol,obj],text=True)
        code=[]
        for line in assembly.splitlines():
            if (row:=re.match(r'^([0-9a-f]+)\t(.*)$',line)):
                code.append(row[2])
                if len(code)*4==phase['code_bytes']:
                    break
        assert len(code)*4==phase['code_bytes']
        instructions[role]=code
        (HERE/f'{role}-{form}-arithmetic.asm').write_text('\n'.join(code)+'\n')
        proof=phase.get('fully_overwritten_column_bank')
        assert bool(proof)==(role=='B')
        if proof:
            assert proof['columns']==width
            copies=[entry for entry in phase['direct_private_maps'] if entry['placement']=='register-column-copy']
            assert [entry['bank'] for entry in copies]==[proof['bank']]
        trace=read(HERE/f'{role}-work.json')['gramschmidt/'+form]
        assert trace['objects']['scored']==sha(obj) and trace['full_liveout_transcript_matches']
        events={}
        for line in trace['trace']:
            if line.startswith('source-work actual '):
                site=line.split(maxsplit=3)[2]
                value=int(re.search(r'emitted_copy_bytes: (\d+)',line).group(1))
                if value:events[site]=value
        work[role]=events
        both[role]={'scored_object_sha256':sha(obj),'copy_bytes':sum(events.values()),
                    'phase_bytes':phase['code_bytes'],'phase_stack':phase['stack_bytes'],
                    'entry_copy_sites':events,'complete_column_proof':proof}
    assert instructions['A']==instructions['B']
    assert sum(work['A'].values())-sum(work['B'].values())==q_bytes
    dropped=work['A'].keys()-work['B'].keys()
    assert len(dropped)==1 and work['A'][next(iter(dropped))]==q_bytes
    assert all(work['A'][key]==value for key,value in work['B'].items())
    scored[form]=both
for name in ('cholesky','doitgen','durbin'):
    for form in ('original','decoded'):
        a,b=(arm['inventory']['cases'][name][form] for arm in arms.values())
        assert a['object']['sha256']==b['object']['sha256']
        assert a['worker']['sha256']==b['worker']['sha256']
        a,b=(arm['boundary_workers']['cases'][name][form] for arm in arms.values())
        assert a['whole']['sha256']==b['whole']['sha256']
write(HERE/'covered-column-output-physical.json',{
    'eligible_for_timing':True,'removed_copy_bytes':q_bytes,
    'arithmetic_instruction_sequences_match':True,'objects':scored,
})
print(scored['original']['A']['copy_bytes'],scored['original']['B']['copy_bytes'],q_bytes)
