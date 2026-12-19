"""Check public affine row and plane schedules on independent directional differences."""
import argparse
import hashlib
import runpy
import struct
import subprocess
import tempfile
from pathlib import Path

from scale_run import check, h, read, sha
from scale_build import ports

lattice = runpy.run_path(str(Path(__file__).resolve().parents[1] /
                             'numeric-transfer/generality.py'))['lattice']


def compile_app(cli, folder, text, dims):
    folder.mkdir()
    source, cfg, app = [folder/f for f in ('advance.mec', 'shape.mcfg', 'app')]
    source.write_text(text)
    spec = ' '.join(map(str, dims))
    cfg.write_text('config := {build: {matrix-shapes: {signal: ['+spec+']\nmemory: ['+spec+']}}}\n')
    cp = subprocess.run([cli, '--config', cfg, 'build', '--backend', 'compact', '--keep-project',
                         '--name', 'test-numeric', '--profile', 'release', '--out', app, source],
                        cwd=folder, env=h['ENV'], capture_output=True, text=True)
    check(cp.returncode == 0, cp.stderr[-750:])
    return app


def test(args, folder, n, periodic, kind):
    deny = kind == 'dependent'
    _, source, inputs, expected, [dims] = lattice(n, deny, periodic)
    if kind == 'shifted':
        source = source.replace('0.5 * a[r,c]', '0.5 * a[r,c + 1u64]')
    if kind == 'overflow':
        source = source.replace('0.5 * a[r,c]', '4.0 * a[r,c]')
    folder.mkdir()
    apps = [compile_app(cli, folder/tag, source, dims)
            for tag, cli in [('old', args.before), ('new', args.after)]]
    meta = read(apps[1].parent/'app.project/entry.metadata.json')
    placements = [r['placement'] for p in meta['numeric_phases'] for r in p['direct_private_maps']]
    info = dict(n=n, periodic=periodic, kind=kind, dims=dims, apps=list(map(sha, apps)),
                placements=placements, source=sha(folder/'new/advance.mec'), checks=[])
    path = folder/'inputs'
    for mode in ('regular', 'empty', 'signed', 'bad-shape', 'alternate-stride' if periodic else 'short'):
        params = {k: v['u64'] for k, v in inputs.items() if 'u64' in v}
        if mode == 'empty':
            params['cycles'] = 0
        if mode == 'short':
            params['cycles'] = 1
        if mode == 'alternate-stride':
            params['stride'] -= 1
        arrays = {k: v['values'].copy() for k,v in inputs.items() if 'values' in v}
        rows, cols = dims
        if mode == 'signed':
            for values in arrays.values():
                values[:] = [-0.0 if i % 3 else 0.0 for i in range(len(values))]
        if kind == 'overflow' and mode == 'regular':
            arrays['signal'][(n+2)*cols+1] = 2.0**1023
        def encode(key):
            if key in params:
                return f'{key} {params[key]}\n'
            height = rows + int(mode == 'bad-shape' and key == 'signal')
            return f'{key} {height} {cols} ' + ' '.join(map(str, arrays[key])) + '\n'
        path.write_text(''.join(map(encode, ports(meta))))
        def call(app, lane):
            return subprocess.run([app, path, lane, '0'], capture_output=True, env=h['ENV'])
        old = call(apps[0], 'entry')
        for lane in ('entry', 'whole'):
            cp = call(apps[1], lane)
            check((cp.returncode, cp.stdout) == (old.returncode, old.stdout),
                  (folder, mode, lane, old.stderr[-200:], cp.stderr[-200:]))
        if mode == 'bad-shape':
            check(old.returncode != 0, 'malformed shape accepted')
        elif kind != 'overflow' or mode != 'regular':
            check(old.returncode == 0, (folder, mode, old.stderr[-300:]))
            a,b = arrays['signal'], arrays['memory']
            jump = params['stride'] if periodic else 1
            for _ in range(params['cycles']):
                for x, y in ((a, b), (b, a)):
                    previous = y.copy()
                    for i in range(jump, 3*jump if periodic else rows-1):
                        if periodic and i % jump in (0, jump-1):
                            continue
                        for c in range(1, cols-1):
                            at = i*cols+c
                            y[at] = ((4.0 if kind == 'overflow' else 0.5)*x[at+(kind=='shifted')]
                                     + 0.125*(x[at+jump*cols]-x[at-jump*cols])
                                     + 0.25*(previous if deny else x)[at-1])
            words = old.stdout.split()
            check(list(map(int,words[:2])) == dims and len(words) == len(a)+2 and
                  all(struct.pack('d',float(w)) == struct.pack('d',v) for w,v in zip(words[2:], a)),
                  (folder, mode, 'wrong cell or shape'))
            if mode == 'regular' and kind in ('centered', 'dependent'):
                check(a == expected, 'independent oracle disagrees')
        info['checks'].append(dict(mode=mode, status=old.returncode, input=sha(path),
                                   output=hashlib.sha256(old.stdout).hexdigest()))
    print(n, periodic, kind, placements, flush=True)
    return info


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    for name in ('before', 'after', 'out'):
        p.add_argument('--'+name, type=Path, required=True)
    args = p.parse_args()
    cases = [(n, plane, 'centered') for n in (39, 42, 47, 56) for plane in (False, True)]
    cases += [(43, True, kind) for kind in ('dependent', 'shifted', 'overflow')]
    with tempfile.TemporaryDirectory() as w:
        results = [test(args, Path(w)/str(i), *case) for i, case in enumerate(cases)]
    h['write'](args.out, results)
