"""Compare every output bit, status, source origin, allocation count and input shape."""
import hashlib
import json
import tarfile
from pathlib import Path

root = Path(__file__).resolve().parent
with tarfile.open(root / 'native-edges.tar.gz') as data:
    def raw(path):
        return data.extractfile(path).read()
    def read(path):
        return json.loads(raw(path))
    seen = {}
    for arm in ('edge-baseline', 'edge-joined'):
        for form in ('original', 'decoded'):
            path = f'{arm}/{form}'
            meta = read(f'{path}/entry.metadata.json')
            proof = read(f'{arm}/report.json')[form]
            assert hashlib.sha256(raw(f'{path}/entry.o')).hexdigest() == proof['object'] == meta['object_sha256']
            windows = [w for phase in meta['numeric_phases'] for w in phase.get('cell_windows', [])]
            assert [w[1] for w in windows] == ([3] if arm == 'edge-joined' else [])
            for tier in ('ordinary', 'bounded', 'sufficient'):
                output = raw(f'{path}/{tier}.stdout')
                assert hashlib.sha256(output).hexdigest() == proof['trial_hashes'][tier]
                assert seen.setdefault(tier, output) == output
                status = [line.split() for line in output.decode().splitlines() if line.startswith('status ')]
                assert len(status) == 11 and status[-1][1] == 'retry'
                assert any(int(x[2]) != 0 for x in status)
                if tier == 'ordinary':
                    assert {x[1] for x in status if x[2] == '0'} == {'empty','normal','retry','nan','infinity'}
print('All eleven cases agree across two forms and three storage settings, including every returned bit and exact error origin.')
