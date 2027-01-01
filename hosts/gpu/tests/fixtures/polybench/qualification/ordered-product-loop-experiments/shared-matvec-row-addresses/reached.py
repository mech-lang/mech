"""Count instructions reached in the accepted and candidate paired-row loops."""
from collections import Counter
import re
import runpy
from common import *

api = runpy.run_path(str(SCRATCH/'row-run-projection-suite/count-native.py'))
arms = {'A':read(BASE), 'B':read(HERE/'qualified/arm/arm.json')}
report = {}
for case in ('bicg','mvt'):
    report[case] = {}
    for role, arm in arms.items():
        forms = arm['inventory']['cases'][case]
        obj = valid(forms['original']['object'])
        assert sha(obj) == sha(valid(forms['decoded']['object']))
        model = read(valid(forms['original']['metadata']))
        code = api['disassemble'](obj)
        loops = {}
        for at, op in code.items():
            if op['op'] != 'cbnz':
                continue
            target = re.search(r'0x[0-9a-f]+', op['args'])
            if target is None:
                continue
            start = int(target[0], 16)
            if not (0 < at-start < 320 and start in code):
                continue
            if any(pc not in code for pc in range(start,at+4,4)):
                continue
            body = [code[pc] for pc in range(start,at+4,4)]
            breakdown = Counter(x['op'].split('.')[0] for x in body)
            if breakdown['fmul'] != 16 or breakdown['uzp1'] != 4:
                continue
            probe = next(start+4*i for i, entry in enumerate(body)
                         if entry['op'] == 'ldr')
            loops[probe] = {'loop':hex(start), 'end':hex(at),
                            'per_pair':len(body),'address_adds':breakdown['add'],
                            'matrix_and_factor_load_instructions':breakdown['ldr'],
                            'stack_accesses':sum('[sp' in inst['args'] for inst in body)}
        assert len(loops)==2, (role,case,loops)
        hits = api['run_counts'](obj.parent,HERE/'probes'/case/role,'mech_compact_closed_v2',
                                {pc:row['loop'] for pc,row in loops.items()})
        for entry in hits['sites']:
            loops[entry['object_offset']]['row_pairs'] = entry['hits_per_call']
        assert sorted(row['row_pairs'] for row in loops.values()) == ([21,63] if case == 'bicg' else [20,80])
        records = list(loops.values())
        report[case][role] = {'object_sha256':sha(obj),'entry_stack_bytes':model['stack_bytes'],
                              'entry_code_bytes':model['code_bytes'],'loops':records,
                              'paired_instructions':sum(x['row_pairs']*x['per_pair'] for x in records),
                              'paired_address_adds':sum(x['row_pairs']*x['address_adds'] for x in records),
                              'paired_stack_accesses':sum(x['row_pairs']*x['stack_accesses'] for x in records)}
write(HERE/'physical.json', report)
print(json.dumps(report,indent=2))
