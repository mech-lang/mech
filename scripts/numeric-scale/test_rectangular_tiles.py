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


def test(args, folder, n, periodic, kind, planes=4):
    deny = kind == 'dependent'
    _, source, inputs, expected, [dims] = lattice(n, deny, periodic, planes=planes)
    if kind == 'long':
        rows, _ = dims
        source = source.replace(f'r == 1u64 || r == {rows}u64', f'r <= 2u64 || r > {rows-2}u64')
        source = source.replace('a[r + 1u64,c]', 'a[r + 2u64,c]')
        source = source.replace('a[r - 1u64,c]', 'a[r - 2u64,c]')
    if kind == 'local':
        source = source.replace('0.25 * a[r,c - 1u64]', '0.25 * old[r,c]')
    if kind == 'adjacent':
        source = source.replace(') | r <-', ' + 0.375 * old[r,c]) | r <-')
    if kind in ('curvature', 'skew', 'cross-row'):
        first, rest = source.split('| false => ', 1)
        _, last = rest.split(') | r <-', 1)
        step = 'h' if periodic else '1u64'
        expression = {
            'curvature': '(a[r,c + 1u64] - a[r,c]) - (a[r,c] - a[r,c - 1u64])',
            'skew': (f'a[r,c] - 0.3 * (a[r,c + 1u64] - a[r,c - 1u64])'
                     f' + 0.1 * a[r + {step},c]'),
            'cross-row': f'a[r,c] - (a[r + {step},c + 1u64] - a[r,c - 1u64])',
        }[kind]
        source = first + '| false => ' + expression + ') | r <-' + last
    if kind in ('accumulate', 'mix'):
        first, rest = source.split('| false => ', 1)
        _, last = rest.split(') | r <-', 1)
        expression = 'old[r,c] + (a[r,c] + a[r,c - 1u64])'
        if kind == 'mix':
            step = 'h' if periodic else '1u64'
            expression = (f'old[r,c] + a[r,c + 1u64] - a[r + {step},c] '
                          f'+ a[r,c] - a[r - {step},c]')
        source = first + '| false => ' + expression + ') | r <-' + last
    if kind == 'overlap':
        step = 'h' if periodic else '1u64'
        extra = (f' + 0.25 * a[r,c + 1u64] - 0.0625 * (a[r + {step},c - 1u64]'
                 f' + a[r - {step},c + 1u64])')
        source = source.replace(') | r <-', extra + ') | r <-')
    if kind == 'shifted':
        source = source.replace('0.5 * a[r,c]', '0.5 * a[r,c + 1u64]')
    if kind == 'overflow':
        source = source.replace('0.5 * a[r,c]', '4.0 * a[r,c]')
    if kind in ('decay', 'fraction', 'nonlinear', 'drift', 'average', 'weighted', 'unequal',
                'attenuate', 'amplify'):
        first, rest = source.split('| false => ', 1)
        _, last = rest.split(') | r <-', 1)
        expression = {
            'decay': 'a[r,c] + a[r,c - 1u64] * 0.5',
            'fraction': 'a[r,c] + a[r,c - 1u64] * 0.3',
            'nonlinear': 'a[r,c] * a[r,c - 1u64] + 0.25 * a[r,c + 1u64]',
            'drift': 'a[r,c - 1u64] * 0.0625 + a[r,c] * 0.25',
            'attenuate': '0.25 * a[r,c] + (a[r,c] - a[r,c - 1u64]) * 0.25',
            'amplify': '0.5 * a[r,c] + (a[r,c] + (a[r,c] + a[r,c])) * 0.5',
            'average': ('0.25 * a[r,c] + a[r,c - 1u64] * 0.25 '
                        '+ 0.25 * a[r + h,c] + a[r,c + 1u64] * 0.25'),
            'weighted': ('0.0625 * (a[r,c + 1u64] - a[r,c - 1u64]) '
                         '+ (a[r + h,c] + a[r - h,c]) * 0.0625 + a[r,c]'),
            'unequal': ('0.0625 * (a[r,c + 1u64] - a[r,c - 1u64]) '
                        '+ 0.25 * (a[r + h,c] + a[r - h,c]) + a[r,c]'),
        }[kind]
        source = first + '| false => ' + expression + ') | r <-' + last
    folder.mkdir()
    apps = [compile_app(cli, folder/tag, source, dims)
            for tag, cli in [('old', args.before), ('new', args.after)]]
    meta = read(apps[1].parent/'app.project/entry.metadata.json')
    placements = [r['placement'] for p in meta['numeric_phases'] for r in p['direct_private_maps']]
    info = dict(n=n, periodic=periodic, kind=kind, dims=dims, apps=list(map(sha, apps)),
                placements=placements, source=sha(folder/'new/advance.mec'), checks=[])
    if args.scales or args.common_scale or args.renewal:
        def count_fused(app):
            asm = subprocess.check_output(['otool','-tv',app.parent/'app.project/entry.o'], text=True)
            return sum(op in ('fmadd', 'fmla.2d') for line in asm.splitlines()
                       for op in line.split()[1:2])
        info['fused'] = list(map(count_fused, apps))
    path = folder/'inputs'
    modes = ['regular', 'empty', 'signed', 'bad-shape', 'alternate-stride' if periodic else 'short']
    if args.scales and kind in ('decay', 'drift', 'centered'):
        modes.extend(['tiny', 'lower', 'upper', 'renew'])
    if (args.common_scale or args.renewal) and kind in ('average', 'weighted', 'unequal'):
        modes.extend(['tiny', 'lower', 'upper', 'renew', 'cancel'])
    if args.expiry:
        modes.extend(['before-limit', 'at-limit'])
    for mode in modes:
        params = {k: v['u64'] for k, v in inputs.items() if 'u64' in v}
        if mode == 'empty':
            params['cycles'] = 0
        if mode == 'short':
            params['cycles'] = 1
        if mode == 'alternate-stride':
            params['stride'] -= 1
        if mode == 'renew':
            params['cycles'] = 177
        arrays = {k: v['values'].copy() for k,v in inputs.items() if 'values' in v}
        rows, cols = dims
        if mode in ('before-limit', 'at-limit'):
            # Start inside the permitted range. A zero left boundary makes
            # the first interior column halve or double on every write.
            # A single call passes several renewal points before the two
            # multiplications round separately or an intermediate overflows.
            shrink = kind == 'attenuate'
            params['cycles'] = (280 if shrink else 257) + int(mode == 'at-limit')
            for values in arrays.values():
                values[:] = [0.0] * len(values)
            probe = (params['stride'] + 1)*cols + 1
            arrays['signal'][probe] = 2.0**(-512 if shrink else 509)
        if mode == 'signed':
            for values in arrays.values():
                values[:] = [-0.0 if i % 3 else 0.0 for i in range(len(values))]
        if mode in ('tiny', 'lower', 'upper'):
            # At the smallest subnormal, round(x/2)+x is x but a fused
            # multiplication and addition gives twice x.
            exponent = dict(tiny=-1074, lower=-512, upper=512)[mode]
            for values in arrays.values():
                values[:] = [2.0**exponent] * len(values)
        if mode == 'cancel':
            for values in arrays.values():
                values[:] = [(2.0**130, 1., -2.0**130, 0.5, -0.0)[i%5] for i in range(len(values))]
        if kind == 'overflow' and mode == 'regular':
            arrays['signal'][(n+2 if periodic else 2)*cols+1] = 2.0**1023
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
            jump = params['stride'] if periodic else (2 if kind=='long' else 1)
            for _ in range(params['cycles']):
                for x, y in ((a, b), (b, a)):
                    previous = y.copy()
                    for i in range(jump, (planes-1)*jump if periodic else rows-jump):
                        if periodic and i % jump in (0, jump-1):
                            continue
                        for c in range(1, cols-1):
                            at = i*cols+c
                            y[at] = ((4.0 if kind == 'overflow' else 0.5)*x[at+(kind=='shifted')]
                                     + 0.125*(x[at+jump*cols]-x[at-jump*cols])
                                     + 0.25*(previous[at] if kind == 'local'
                                             else (previous if deny else x)[at-1]))
                            if kind == 'overlap':
                                y[at] += 0.25*x[at+1]
                                y[at] -= 0.0625*(x[at+jump*cols-1]+x[at-jump*cols+1])
                            if kind == 'adjacent':
                                y[at] += 0.375*previous[at]
                            if kind == 'curvature':
                                y[at] = (x[at+1]-x[at]) - (x[at]-x[at-1])
                            if kind == 'skew':
                                y[at] = x[at] - 0.3*(x[at+1]-x[at-1]) + 0.1*x[at+jump*cols]
                            if kind == 'cross-row':
                                y[at] = x[at] - (x[at+jump*cols+1]-x[at-1])
                            if kind == 'accumulate':
                                y[at] = previous[at] + (x[at] + x[at-1])
                            if kind == 'mix':
                                y[at] = previous[at] + x[at+1] - x[at+jump*cols] + x[at] - x[at-jump*cols]
                            if kind in ('decay', 'fraction'):
                                y[at] = x[at] + x[at-1]*(0.5 if kind=='decay' else 0.3)
                            if kind == 'nonlinear':
                                y[at] = x[at]*x[at-1] + 0.25*x[at+1]
                            if kind == 'drift':
                                y[at] = x[at-1]*0.0625 + x[at]*0.25
                            if kind == 'attenuate':
                                y[at] = 0.25*x[at] + (x[at]-x[at-1])*0.25
                            if kind == 'amplify':
                                y[at] = 0.5*x[at] + (x[at]+(x[at]+x[at]))*0.5
                            if kind == 'average':
                                y[at] = (0.25*x[at] + x[at-1]*0.25
                                         + 0.25*x[at+jump*cols] + x[at+1]*0.25)
                            if kind in ('weighted', 'unequal'):
                                y[at] = (0.0625*(x[at+1]-x[at-1])
                                         + (x[at+jump*cols]+x[at-jump*cols])
                                         * (0.0625 if kind=='weighted' else 0.25) + x[at])
            if mode == 'before-limit':
                # The amplified output is still finite even though
                # factoring out the common half would overflow first.
                check(a[probe] == 2.0**(-1072 if shrink else 1023), 'wrong limit precondition')
            if mode == 'at-limit' and shrink:
                # With x = 2^-1073, 0.25*x rounds to zero. Deferring
                # the scale after the proof expires would give 2^-1074.
                check(a[probe] == 0.0 and b[probe] == 2.0**-1073,
                      'underflow counterexample not reached')
            elif mode == 'at-limit':
                # The ordinary checked path permits a final infinity.
                check(a[probe] == float('inf'), 'late overflow not reached')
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
    mode = p.add_mutually_exclusive_group()
    mode.add_argument('--same-cell', action='store_true')
    mode.add_argument('--overlap', action='store_true')
    mode.add_argument('--bands', action='store_true')
    mode.add_argument('--sequential', action='store_true')
    mode.add_argument('--joined', action='store_true')
    mode.add_argument('--balance', action='store_true')
    mode.add_argument('--scales', action='store_true')
    mode.add_argument('--common-scale', action='store_true')
    mode.add_argument('--renewal', action='store_true')
    mode.add_argument('--expiry', action='store_true')
    mode.add_argument('--shifted-streams', action='store_true')
    mode.add_argument('--carried-rows', action='store_true')
    args = p.parse_args()
    cases = [(n, plane, 'centered') for n in (39, 42, 47, 56) for plane in (False, True)]
    cases += [(43, True, kind) for kind in ('dependent', 'shifted', 'overflow')]
    if args.same_cell:
        cases = [(n, plane, 'local') for n in (57, 64, 79, 91) for plane in (False, True)]
        cases.extend((65, plane, 'dependent') for plane in (False, True))
    if args.sequential:
        # Exercise all possible pair remainders, scalar tails and a
        # dependence on the preceding cell of the destination.
        cases = [(n, plane, 'local') for n in (64, 75, 78, 83, 86, 92) for plane in (False, True)]
        cases.extend((83, plane, 'dependent') for plane in (False, True))
    if args.overlap:
        cases = [(n, plane, 'overlap') for n in (51, 60, 71, 94) for plane in (False, True)]
        cases += [(55, False, 'dependent'), (61, True, 'centered')]
    if args.joined:
        # Half-pack shifts between two reads can share a lane across
        # consecutive pairs. At the right edge only one neighbor exists.
        cases = [(n, plane, kind) for n in (57, 68, 78) for plane in (False, True)
                 for kind in ('adjacent', 'overlap', 'local', 'dependent')]
    if args.balance:
        cases = [(n, plane, kind) for n in (65, 74) for plane in (False, True)
                 for kind in ('accumulate', 'mix', 'adjacent', 'overlap', 'local', 'dependent')]
    if args.scales:
        cases = [(n, True, kind, planes) for n, planes in ((13, 5), (32, 6), (43, 7))
                 for kind in ('decay', 'drift', 'centered', 'fraction', 'nonlinear', 'dependent')]
        cases += [(17, True, 'overflow'), (33, True, 'overflow', 5), (23, False, 'decay')]
    if args.common_scale:
        cases = [(n, True, kind, planes) for n, planes in ((13,5), (34,6), (41,7))
                 for kind in ('average','weighted','unequal','nonlinear','dependent')]
    if args.renewal:
        cases = [(n, True, kind, planes) for n, planes in ((14,4), (31,7), (38,9))
                 for kind in ('average','weighted','unequal','nonlinear','dependent')]
    if args.expiry:
        cases = [(n, True, kind, planes) for n, planes in ((29,5), (36,6))
                 for kind in ('attenuate', 'amplify')]
    if args.shifted_streams:
        cases = [(n, plane, kind) for n, plane in ((64, False), (69, True), (78, False))
                 for kind in ('curvature', 'skew', 'cross-row', 'centered', 'dependent')]
    if args.carried_rows:
        cases = [(n, False, kind) for n in (12, 18, 23, 28)
                 for kind in ('centered', 'local', 'long', 'dependent')]
    if args.bands:
        cases = [(n, False, kind) for n in (76, 91) for kind in ('centered', 'long', 'overlap')]
        cases += [(n, True, 'centered', planes) for n, planes in ((23, 7), (28, 9), (43, 5))]
        cases += [(72, False, 'overflow'), (23, True, 'centered', 4),
                  (79, False, 'dependent'), (77, False, 'shifted'), (80, False, 'local')]
    with tempfile.TemporaryDirectory() as w:
        results = [test(args, Path(w)/str(i), *case) for i, case in enumerate(cases)]
    if args.same_cell:
        for r in results:
            check((r['apps'][0] != r['apps'][1]) == (r['kind'] == 'local'),
                  ('incorrect same-cell selection', r['dims'], r['kind']))
    if args.sequential:
        for r in results:
            changed = r['apps'][0] != r['apps'][1]
            partial = (r['n']//2) % 4 != 0
            check(changed == (r['kind'] == 'local' and partial),
                  ('sequential group selection', r['dims'], r['kind'], changed))
    if args.overlap:
        for r in results:
            check((r['apps'][0] != r['apps'][1]) == (r['kind'] == 'overlap'),
                  ('incorrect overlap selection', r['dims'], r['kind']))
    if args.bands:
        for r in results:
            selected = 'pipelined-bands' in r['placements']
            check(selected == (r['apps'][0] != r['apps'][1]), ('unexpected change',r['dims']))
            if r['kind'] in ('dependent','shifted','local') or (r['periodic'] and r['dims'][0]==4*r['n']):
                check(not selected, ('incorrect band selection',r['dims'],r['kind']))
        for periodic in (False,True):
            check(any(r['periodic']==periodic and 'pipelined-bands' in r['placements'] for r in results),
                  ('band schedule never selected',periodic))
    if args.joined:
        for r in results:
            changed = r['apps'][0] != r['apps'][1]
            check(changed == (r['kind'] in ('adjacent', 'overlap')),
                  ('overlapping immutable packs', r['dims'], r['kind'], changed))
    if args.balance:
        for r in results:
            changed = r['apps'][0] != r['apps'][1]
            check(changed == (r['kind'] in ('accumulate', 'mix')),
                  ('SIMD and memory instruction balance', r['dims'], r['kind'], changed))
    if args.scales:
        for r in results:
            changed = r['apps'][0] != r['apps'][1]
            expected = (r['periodic'] and 'fixed-windows' in r['placements']
                        and r['kind'] in ('decay', 'drift', 'centered', 'overflow'))
            check(changed == expected, ('exact scaling eligibility',r['dims'],r['kind'],changed))
            check(r['fused'][0] == 0 and (r['fused'][1] > 0) == expected,
                  ('reached fused expressions',r['dims'],r['kind'],r['fused']))
        check(any(r['fused'][1] for r in results), 'no exact multiplication reached')
    if args.common_scale:
        for r in results:
            changed = r['apps'][0] != r['apps'][1]
            expected = 'fixed-windows' in r['placements'] and r['kind'] in ('average', 'weighted')
            check(changed == expected, ('shared scale eligibility',r['dims'],r['kind'],changed))
            if expected and r['kind'] == 'average':
                check(r['fused'][0] > 0 and r['fused'][1] == 0, ('unfactored average',r['dims']))
        check(any(r['apps'][0]!=r['apps'][1] for r in results), 'no shared scale reached')
    if args.renewal:
        for r in results:
            changed = r['apps'][0] != r['apps'][1]
            # A four-way mean is growth-limited. The smaller dyadic
            # coefficients in the other filters are precision-limited.
            expected = 'fixed-windows' in r['placements'] and r['kind'] == 'average'
            check(changed == expected and r['fused'][0]==r['fused'][1],
                  ('range renewal selection',r['dims'],r['kind'],changed))
        check(any(r['apps'][0]!=r['apps'][1] for r in results), 'no extended proof reached')
    if args.expiry:
        for kind in ('attenuate', 'amplify'):
            check(any(r['kind']==kind and 'fixed-windows' in r['placements']
                      and r['apps'][0]!=r['apps'][1] for r in results),
                  ('no changed fixed window reached', kind))
    if args.shifted_streams:
        for result in results:
            if result['kind'] not in ('curvature', 'skew'):
                check(result['apps'][0] == result['apps'][1],
                      ('unproved neighboring streams', result['kind'], result['dims']))
        for kind in ('curvature', 'skew'):
            check(any(r['kind']==kind and r['apps'][0]!=r['apps'][1] for r in results),
                  ('no shifted stream execution', kind))
    if args.carried_rows:
        for r in results:
            if r['kind'] in ('dependent', 'long') or r['n'] % 2:
                check(r['apps'][0] == r['apps'][1],
                      ('unexpected carried rows', r['kind'], r['dims']))
        for kind in ('centered', 'local'):
            check(any(r['kind']==kind and r['apps'][0]!=r['apps'][1] for r in results),
                  ('no partial row pair selected', kind))
    h['write'](args.out, results)
