"""Count validation and stores in the reached, private four-cell correction."""
import runpy

from common import BASE, HERE, SCRATCH, read, sha, valid, write

api = runpy.run_path(str(SCRATCH / 'row-run-projection-suite/count-native.py'))
prefix = read(HERE / 'physical.json')
result = {}
for role, path in {'A': BASE, 'B': HERE / 'qualified/arm/arm.json'}.items():
    result[role] = {}
    for format, actor in read(path)['inventory']['cases']['cholesky'].items():
        obj = valid(actor['object'])
        phase, = read(valid(actor['metadata']))['numeric_phases']
        start = prefix[role][format]['backedge_offset'] + 4
        code = api['disassemble'](obj)
        stores = []
        checks = []
        divides = []
        for address in range(start, start + 4 * 175, 4):
            inst = code[address]
            if inst['op'] == 'and' and inst['args'].endswith('#0x7ff0000000000000'):
                checks.append(address)
            if inst['op'] == 'fdiv':
                divides.append(address)
            if inst['op'] == 'str' and inst['args'].startswith('d'):
                stores.append(address)
                if len(stores) == 4:
                    break
        assert len(stores) == len(divides) == 4, (role, format, stores, divides)
        assert len(checks) == (8 if role == 'A' else 1), (role, format, checks)
        assert max(checks) < stores[0]
        if role == 'B':
            assert max(divides) < min(checks)
        sites = {off: 'store-' + str(i) for i, off in enumerate(stores)}
        sites.update({off: 'divide-' + str(i) for i, off in enumerate(divides)})
        # A position-independent compare beside each exponent mask witnesses
        # actual execution of the check without replaying a branch.
        for index, offset in enumerate(checks):
            cmp = next(pos for pos in range(offset + 4, offset + 16, 4)
                       if code[pos]['op'] == 'cmp')
            sites[cmp] = 'check-' + str(index)
        report = api['run_counts'](obj.parent, HERE / 'correction-counted' / role / format,
                                   phase['symbol'], sites)
        per_call = {entry['group']: entry['hits_per_call'] for entry in report['sites']}
        assert set(per_call.values()) == {162}, per_call
        result[role][format] = {
            'groups': 162,
            'checks': len(checks) * 162,
            'divisions': len(divides) * 162,
            'stores': len(stores) * 162,
            'first_check_at': checks[0],
            'first_store_at': stores[0],
            'last_store_at': stores[-1],
            'receipt_sha256': sha(HERE / 'correction-counted' / role / format / 'counts.json'),
            'object_sha256': sha(obj),
        }
        print(role, format, result[role][format], flush=True)
write(HERE / 'correction-physical.json', result)
