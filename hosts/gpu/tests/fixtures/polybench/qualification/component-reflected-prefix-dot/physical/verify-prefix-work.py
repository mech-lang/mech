"""Count the reached straight-line prefix admission in the scored objects."""
from common import BASE, FIXTURE, HERE, read, sha, valid, write
from pathlib import Path
import re
import subprocess

arms = {'A':read(BASE), 'B':read(HERE/'qualified/arm/arm.json')}
inputs = next(case['inputs'] for case in read(FIXTURE/'cases.json')['cases'] if case['name']=='durbin')
pivots = list(range(2, inputs['n']['u64']+1))
work = {}
for role, arm in arms.items():
    measured = work[role] = {}
    for form in ('original','decoded'):
        obj = valid(arm['inventory']['cases']['durbin'][form]['object'])
        [phase] = read(obj.with_suffix('.metadata.json'))['numeric_phases']
        assembly = subprocess.check_output(['otool','-tvV','-p','_'+phase['symbol'],obj],text=True)
        listing = HERE/f'{role}-{form}-phase.asm'
        listing.write_text(assembly)
        instructions = {}
        for line in assembly.splitlines():
            if (row:=re.match(r'^([0-9a-f]+)\t([^\t]+)(?:\t(.*))?$',line)):
                address, op, args = row.groups()
                address = int(address,16)
                if address >= phase['code_bytes']:
                    break
                instructions[address] = (op,args or '')
        # The outer phase's cutoff comparison branches into the selected
        # fold; its first shift by one prepares the vector pair count.
        entry = int(next(args for op,args in instructions.values() if op=='b.ls'),16)
        setup = {}
        for addr in range(entry,phase['code_bytes'],4):
            op,args = instructions[addr]
            if op=='lsr' and args.endswith(', #1'):
                break
            setup[addr] = (op,args)
        assert setup and all(op not in ('b','ret','retab') for op,_ in setup.values())
        assert len(setup) == {'A':38,'B':4}[role], setup
        # The selected SIMD inner body has one paired multiply, two ordered
        # additions and the shared countdown; its opcodes are identical.
        multiply = next(a for a,(op,_) in instructions.items() if a >= entry and op=='fmul.2d')
        body = [instructions[a][0] for a in range(multiply-24,multiply+20,4)]
        assert body == ['ldur','ldr','sub','sub','add','ext.16b','fmul.2d','fadd','mov','fadd','cbnz']
        prefix = phase.get('reflected_prefix_dot')
        assert (prefix is not None)==(role=='B')
        if prefix:
            assert prefix['maximum']>=max(pivots)-1
        scope = arm['boundary_workers']['cases']['durbin'][form]
        assert scope['object_sha256']==sha(obj)
        assert sha(Path(scope['whole']['argv'][0]))==scope['whole']['sha256']
        valid(arm['inventory']['cases']['durbin'][form]['worker'])
        edge = read(HERE/f'edge-{"baseline" if role=="A" else "candidate"}/receipt.json')[form]
        assert edge['object_sha256'] == sha(obj)
        measured[form] = {'object_sha256':sha(obj), 'assembly_sha256':sha(listing),
                          'phase_bytes':phase['code_bytes'], 'stack_bytes':phase['stack_bytes'],
                          'instructions_per_prefix_before_pair_setup':len(setup),
                          'instructions':list(setup.items()), 'body_opcodes':body,
                          'prefix_proof':prefix}
    assert all(measured['original'][field]==measured['decoded'][field]
               for field in ('phase_bytes','stack_bytes','instructions','body_opcodes','prefix_proof'))
for name in ('cholesky','doitgen','bicg','mvt'):
    for form in ('original','decoded'):
        a,b = (arm['boundary_workers']['cases'][name][form] for arm in arms.values())
        assert a['object_sha256']==b['object_sha256']
        assert a['whole']['sha256']==b['whole']['sha256']
        assert len({arm['inventory']['cases'][name][form]['worker']['sha256'] for arm in arms.values()})==1
a,b = [work[role]['original']['instructions_per_prefix_before_pair_setup'] for role in 'AB']
write(HERE/'reflected-prefix-dot-physical.json',
      {'eligible_for_timing':True, 'pivots':len(pivots),
       'simd_pairs':sum((k-1)//2 for k in pivots),
       'scalar_tails':sum((k-1)%2 for k in pivots),
       'candidate_bounds_at_phase_entry':True,
       'eliminated_prefix_setup_instructions':(a-b)*len(pivots),
       'instruction_scope':'selected prefix setup before the unchanged paired-loop setup and excluding outer admission',
       'exact_scored_objects':work})
print(f'{a} to {b} instructions per prefix, {(a-b)*len(pivots)} eliminated inside the recurring dot')
