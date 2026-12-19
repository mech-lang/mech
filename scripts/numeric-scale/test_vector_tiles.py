"""Exercise long vector spans and tiled two-stage dataflow through the public CLI."""
import argparse
import hashlib
import random
import runpy
import struct
import subprocess
import tempfile
from pathlib import Path

from scale_run import check, h, read, sha

filter_bank = runpy.run_path(str(Path(__file__).resolve().parents[1] /
                                'numeric-transfer/applications.py'))['filter_bank']


def build(cli, folder, text, n):
    folder.mkdir()
    source, cfg, app = [folder/f for f in ('filter.mec', 'shape.mcfg', 'app')]
    source.write_text(text)
    cfg.write_text('config := {build: {matrix-shapes: {samples: [%d 1]\npad: [%d 1]}}}\n' % (n,n))
    cp = subprocess.run([cli, '--config', cfg, 'build', '--backend', 'compact', '--keep-project',
                         '--name', 'test-numeric', '--profile', 'release', '--out', app, source],
                        cwd=folder, env=h['ENV'], capture_output=True, text=True)
    check(cp.returncode == 0, cp.stderr[-700:])
    return app


def probe(args, work, n, kind):
    item = filter_bank(random.Random(n), n)
    source = item['mech'].replace(f', {n}u64, steps<u64>', ', extent<u64>, steps<u64>')
    if kind == 'broadcast':
        source = source.replace('line[i + 1u64]', 'line[1u64]')
    if kind == 'growth':
        source = source.replace('0.625 * line[i]', '2.0 * line[i]')
    folder = work/f'{kind}-{n}'
    folder.mkdir()
    apps = [build(cli, folder/tag, source, n) for tag, cli in [('before', args.before), ('after', args.after)]]
    info = read(apps[1].parent/'app.project/entry.metadata.json')
    placements = [r['placement'] for p in info['numeric_phases'] for r in p['direct_private_maps']]
    tiled = kind == 'damped' and n % 2 == 0
    check(placements.count('tiled-vector-pair') == 2 * int(tiled), (kind, n, placements))
    record = dict(kind=kind, width=n, placements=placements, apps=list(map(sha, apps)),
                  source=sha(apps[1].parent/'filter.mec'), checks=[])
    path = folder/'input'
    for steps, mode in [(0,'normal'),(1,'normal'),(21,'normal'),(2,'signed'),
                        (2,'outside-bound'),(1,'selector-miss'),(1,'shape-miss')]:
        x, y = [item['inputs'][k]['values'].copy() for k in ('samples','pad')]
        if mode == 'signed':
            x = [-0.0 if i % 3 else 0.0 for i in range(n)]
            y = [-0.0]*n
        if mode == 'outside-bound':
            x[n//2] = 2.0**650
        header = n + (mode == 'shape-miss')
        extent = n + (mode == 'selector-miss')
        path.write_text(f'samples {header} 1 ' + ' '.join(map(str,x)) +
                        f'\npad {n} 1 ' + ' '.join(map(str,y)) + f'\nextent {extent}\nsteps {steps}\n')
        def run(app, lane):
            return subprocess.run([app, path, lane, '0'], capture_output=True, env=h['ENV'])
        old, entry, whole = run(apps[0], 'entry'), run(apps[1], 'entry'), run(apps[1], 'whole')
        check(old.returncode == entry.returncode == whole.returncode and
              old.stdout == entry.stdout == whole.stdout, (n, mode, entry.stderr, whole.stderr))
        info = dict(mode=mode, steps=steps, input=sha(path), status=entry.returncode,
                    output=hashlib.sha256(entry.stdout).hexdigest())
        if mode.endswith('miss'):
            check(entry.returncode != 0, ('accepted invalid input', n, mode))
        else:
            check(entry.returncode == 0, (entry.stderr, whole.stderr))
            for _ in range(steps):
                for i in range(1, n-1):
                    plus = x[0] if kind == 'broadcast' else x[i+1]
                    y[i] = (2.0 if kind == 'growth' else 0.625)*x[i] + (0.125*plus - 0.0625*x[i-1])
                for i in range(1, n-1):
                    x[i] = 0.625*y[i] + (0.125*y[i-1] - 0.0625*y[i+1])
            words = entry.stdout.split()
            check(list(map(int,words[:2])) == [n,1] and len(words) == 2+n, 'bad shape')
            check(all(struct.pack('d',float(word)) == struct.pack('d',v)
                      for word, v in zip(words[2:], x)), ('nonidentical cell', n, mode))
        record['checks'].append(info)
    print(kind, n, placements, flush=True)
    return record


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    for key in ['before', 'after', 'out']:
        parser.add_argument('--'+key, required=True, type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as w:
        # All four packed remainders, scalar tails, larger than a stack loan,
        # and negative cases that cannot use the paired schedule.
        inputs = [(n, 'damped') for n in [71, 72, 74, 76, 78, 193, 2066]]
        inputs += [(92, 'broadcast'), (102, 'growth')]
        results = [probe(args, Path(w), *case) for case in inputs]
        h['write'](args.out, results)
