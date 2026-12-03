"""Count the reached full-width row groups on the two optimization actors."""
from collections import Counter
import re
import runpy

from common import HERE, SCRATCH, read, sha, valid, write

api = runpy.run_path(str(SCRATCH/'row-run-projection-suite/count-native.py'))
arm = read(HERE/'qualified/arm/arm.json')
report = {}
for case in ('bicg', 'mvt'):
    report[case] = {}
    for form, record in arm['inventory']['cases'][case].items():
        obj = valid(record['object'])
        code = api['disassemble'](obj)
        loops = []
        for pc, inst in code.items():
            if inst['op'] != 'cbnz' or '<_mech_compact_closed_v2' not in inst['args']:
                continue
            target = re.search(r', 0x([0-9a-f]+)', inst['args'])
            if target is None:
                continue
            start = int(target[1], 16)
            if not 0 < pc-start < 340:
                continue
            body = [code[at] for at in range(start, pc + 1, 4)]
            ops = Counter(op['op'] for op in body)
            if not (ops['fmul.2d'] == 12 and ops['uzp1.2d'] == ops['uzp2.2d'] == 3):
                continue
            probe = next(at for at in range(start, pc + 1, 4) if code[at]['op'] == 'fmul.2d')
            loops.append({'probe':probe, 'first':start, 'backedge':pc, 'instructions':len(body),
                          'stack_transfers':sum('[sp' in op['args'] or '[x29' in op['args'] for op in body),
                          'operations':dict(ops)})
        assert len(loops) == 2, (case, form, loops)
        probe = HERE/'counted'/case/form
        counts = api['run_counts'](obj.parent, probe, 'mech_compact_closed_v2',
                                   {item['probe']:'six-row-body' for item in loops})
        hits = {event['object_offset']:event['hits_per_call'] for event in counts['sites']}
        for item in loops:
            item['reached'] = hits[item['probe']]
        per_call = sum(hits.values())
        assert per_call == (133 if case=='bicg' else 0), (case, form, hits)
        report[case][form] = {'iterations':per_call, 'ordered_products':24*per_call,
                              'reached_instructions':sum(x['instructions']*x['reached'] for x in loops),
                              'reached_stack_accesses':sum(x['stack_transfers']*x['reached'] for x in loops),
                              'loops':loops, 'object_sha256':sha(obj)}
        print(case, form, report[case][form], flush=True)
write(HERE/'physical.json',report)
