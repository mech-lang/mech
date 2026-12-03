"""Count the executed four-row Cholesky prefix in both saved compilers."""
from collections import Counter
import re
import runpy

from common import BASE, HERE, SCRATCH, read, sha, valid, write

api = runpy.run_path(str(SCRATCH / 'row-run-projection-suite/count-native.py'))
arms = {'A': BASE, 'B': HERE / 'qualified/arm/arm.json'}

def prefix_loop(object_path, symbol):
    code = api['disassemble'](object_path)
    symbol_offset = api['MACH']['symbol'](HERE, str(object_path), symbol)
    matches = []
    for address, inst in code.items():
        if inst['op'] != 'cbnz' or '<_' + symbol not in inst['args']:
            continue
        target = re.search(r', 0x([0-9a-f]+)', inst['args'])
        if not target:
            continue
        start = int(target[1], 16)
        if not symbol_offset <= start < address:
            continue
        body = [code[offset] for offset in range(start, address + 1, 4)]
        ops = Counter(row['op'] for row in body)
        loads = sum(row['op'] == 'ldr' and row['args'].startswith('q') for row in body)
        if loads == 5 and ops['fmul.2d'] == 4:
            matches.append((start, address, body, loads))
    assert len(matches) == 1, (object_path, matches)
    return matches[0]

result = {}
for role, manifest in arms.items():
    result[role] = {}
    for form, record in read(manifest)['inventory']['cases']['cholesky'].items():
        obj = valid(record['object'])
        phase, = read(valid(record['metadata']))['numeric_phases']
        symbol = phase['symbol']
        start, end, body, loads = prefix_loop(obj, symbol)
        probe = HERE / 'counted' / role / form
        receipt = api['run_counts'](obj.parent, probe, symbol, {start: 'four-row-prefix'})
        hits = receipt['sites'][0]['hits_per_call']
        counts = Counter(row['op'] for row in body)
        result[role][form] = {
            'object_sha256': sha(obj),
            'phase_code_bytes': phase['code_bytes'],
            'phase_stack_bytes': phase['stack_bytes'],
            'first_offset': start,
            'backedge_offset': end,
            'iterations': hits,
            'ordered_products': 8 * hits,
            'vector_loads': loads * hits,
            'scalar_adds': counts['fadd'] * hits,
            'vector_adds': counts['fadd.2d'] * hits,
            'instructions': len(body) * hits,
            'receipt_sha256': sha(probe / 'counts.json'),
            'body': body,
        }
        print(role, form, hex(start), hex(end), hits, dict(counts), flush=True)
for form in ('original', 'decoded'):
    previous, current = (result[role][form] for role in 'AB')
    assert previous['iterations'] == current['iterations'] == 978
    assert previous['ordered_products'] == current['ordered_products']
    assert previous['vector_loads'] == current['vector_loads']
    assert current['scalar_adds'] == previous['vector_adds'] == 0
    assert current['vector_adds'] * 2 == previous['scalar_adds']
    assert current['instructions'] < previous['instructions']
write(HERE / 'physical.json', result)
