"""Count reached dot terms, stores and shared SIMD loads in the linked Objects."""
import runpy

from common import *

api = runpy.run_path(str(SCRATCH/'row-run-projection-suite/count-native.py'))
arms = {'A': BASE, 'B': HERE/'qualified/arm/arm.json'}
sites = {
    'A': {
        0x50:'state_visit', 0xe0:'ordinary_vector', 0x114:'ordinary_scalar',
        0x3e0:'ordinary_vector', 0x414:'ordinary_scalar',
        0x230:'pair_vector', 0x284:'pair_scalar', 0x2e8:'pair_dependency',
        0x340:'pair_first_store', 0x348:'pair_last_store',
    },
    'B': {
        0x50:'state_visit', 0xe0:'ordinary_vector', 0x114:'ordinary_scalar',
        0x690:'ordinary_vector', 0x6c4:'ordinary_scalar',
        0x4cc:'pair_vector', 0x520:'pair_scalar', 0x58c:'pair_dependency',
        0x5ec:'pair_first_store', 0x5f4:'pair_last_store',
        0x234:'wide_vector', 0x2ec:'wide_dependency', 0x354:'wide_dependency',
        0x35c:'wide_dependency', 0x3cc:'wide_dependency', 0x3d4:'wide_dependency',
        0x3dc:'wide_dependency', 0x434:'wide_store', 0x43c:'wide_store',
        0x444:'wide_store', 0x44c:'wide_store',
    },
}
loops = {
    'A': {'pair_vector': (0x230, 0x26c, 3)},
    'B': {'wide_vector': (0x234, 0x294, 5), 'pair_vector': (0x4cc, 0x508, 3)},
}
report = {}
for role, arm in arms.items():
    report[role] = {}
    for form, row in read(arm)['inventory']['cases']['cholesky'].items():
        obj = valid(row['object'])
        phase = read(valid(row['metadata']))['numeric_phases'][0]
        archive = HERE/'probes'/role/form
        counts = api['run_counts'](obj.parent, archive, phase['symbol'], sites[role])
        totals = {name: 0 for name in set(sites[role].values())}
        for entry in counts['sites']:
            totals[entry['group']] += entry['hits_per_call']
        assert totals['pair_first_store'] == totals['pair_last_store'] == totals['pair_dependency']
        assert totals['ordinary_vector'] == 570 and totals['ordinary_scalar'] == 57
        assert totals['pair_scalar'] == 0
        terms = 2*totals['ordinary_vector'] + totals['ordinary_scalar']
        terms += 4*totals['pair_vector'] + totals['pair_dependency']
        terms += 8*totals.get('wide_vector', 0) + totals.get('wide_dependency', 0)
        assert terms == 10659
        if role == 'B':
            assert totals['wide_store'] == 648 and totals['wide_dependency'] == 972
            assert totals['pair_last_store'] == 18 and totals['wide_vector'] == 978
        ops = api['disassemble'](obj)
        loads = 0
        instructions = 0
        for group, (start, backedge, expected_loads) in loops[role].items():
            assert ops[backedge]['op'] == 'cbnz' and hex(start) in ops[backedge]['args']
            loop = [ops[pc] for pc in range(start, backedge+1, 4)]
            vector_loads = sum(op['op'] == 'ldr' and op['args'].startswith('q') for op in loop)
            assert vector_loads == expected_loads
            loads += totals[group]*vector_loads
            instructions += totals[group]*len(loop)
        report[role][form] = {
            'events': totals, 'terms': terms, 'shared_prefix_vector_loads': loads,
            'shared_prefix_loop_instructions': instructions, 'phase_code_bytes': phase['code_bytes'],
            'phase_stack_bytes': phase['stack_bytes'], 'object_sha256': sha(obj),
            'count_manifest_sha256': sha(archive/'counts.json'),
        }
for form in ('original','decoded'):
    first, second = [report[role][form] for role in 'AB']
    assert first['events']['state_visit'] == second['events']['state_visit'] == 170
    assert first['shared_prefix_vector_loads'] == 6840 and second['shared_prefix_vector_loads'] == 5376
    assert first['shared_prefix_loop_instructions'] == 36480 and second['shared_prefix_loop_instructions'] == 27042
write(HERE/'physical.json',report)
print(json.dumps(report,indent=2))
