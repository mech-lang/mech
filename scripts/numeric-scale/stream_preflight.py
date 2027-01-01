"""Cross-check both streaming adapters against the archived MINI values before scaling."""
import argparse
from pathlib import Path
import struct
import subprocess
from tempfile import TemporaryDirectory

from scale_build import check, mini, read, h


def preflight(build, verifier):
    index = read(build/'index.json')
    check(len(index['cases']) == len(mini), 'incomplete preflight')
    with TemporaryDirectory() as d:
        ref, data, actual = [Path(d) / s for s in ('ref', 'input', 'actual')]
        for n, case in mini.items():
            folder = build/'mini'/n
            r = read(folder/'receipt.json')
            values = subprocess.check_output([folder/'entry', 'inputs'], env=h['ENV'])
            fields = {}
            for line in values.decode().splitlines():
                key, *words = line.split()
                fields[key] = [float(x) for x in words]
            check(set(fields) == set(r['ports']), n)
            for key, cells in fields.items():
                a = case['inputs'][key]
                wanted = (a['shape']+a['values'] if 'shape' in a else [a['u64']]) if isinstance(a,dict) else [a]
                check(wanted == cells, (n,key))
            data.write_bytes(values)
            expected = struct.pack(f'={len(case["expected"])}d', *case['expected'])
            ref.write_bytes(expected)
            for lane in ['entry', 'whole']:
                ctrl = subprocess.run([folder/lane, '1' if lane=='entry' else 'whole'],
                                      capture_output=True, check=True, env=h['ENV'])
                check(ctrl.stdout == expected * (1 if lane=='entry' else 2), (n,lane))
                with actual.open('wb') as out:
                    subprocess.run([folder/'app', data, lane, '33556480'], stdout=out,
                                   stderr=subprocess.PIPE, check=True, env=h['ENV'])
                verify = [verifier, ref, actual, *(f'{a}x{b}' for a,b in r['shapes'])]
                subprocess.run(verify, capture_output=True, check=True)
            # A wrong first output, a NaN and an abbreviated live-out must all be refused.
            for bad in [struct.pack('=d', 1e99) + expected[8:], struct.pack('=d', float('nan')) + expected[8:],
                        expected[:-8]]:
                ref.write_bytes(bad)
                check(subprocess.run(verify,capture_output=True).returncode != 0, (n,'invalid output accepted'))
            print(n, 'pass', flush=True)


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    p.add_argument('build', type=Path)
    p.add_argument('verifier', type=Path)
    args = p.parse_args()
    preflight(args.build, args.verifier)
