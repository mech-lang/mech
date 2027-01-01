"""Verify reductions with diverse sink lifetimes on runtime-owned private banks."""
import argparse
import hashlib
from pathlib import Path
import random
import runpy
import struct
import subprocess
import tempfile

from scale_build import ports
from scale_run import check, h, read, sha

SCRIPTS = Path(__file__).resolve().parents[1]
sample = runpy.run_path(str(SCRIPTS/'test-column-reduction-groups.py'))['sample']
interference = runpy.run_path(str(SCRIPTS/'numeric-transfer/applications.py'))['interference']


def cases():
    for label, extra in [
        ('mutation', dict(full=True)),
        ('store', dict(heights=(98,), mutate=False, full=True)),
        ('many', dict(heights=(17, 97), first=True)),
        ('shorter', dict(heights=(2,), steps=5)),
        ('foreign', dict(other=True, full=True)),
        ('skew', dict(skew=True, heights=(97,))),
    ]:
        name, text, case, shapes, selected, _, _ = sample(label, rows=95, columns=93, **extra)
        yield name, text, case, shapes, selected
    for m, n in [(47, 131), (93, 101), (106, 144)]:
        r = interference(random.Random(m*65537+n), m, n)
        yield r['name'], r['mech'], r, r['shapes'], True


def build(cli, folder, text, shapes):
    folder.mkdir()
    source, config, app = [folder/f for f in ('experiment.mec', 'shape.mcfg', 'app')]
    source.write_text(text)
    options = []
    if shapes:
        config.write_text('config := {build: {matrix-shapes: {\n' + '\n'.join(shapes) + '\n}}}\n')
        options = ['--config', config]
    cp = subprocess.run([cli, *options, 'build', '--backend', 'compact', '--keep-project',
                         '--name', 'test-numeric', '--profile', 'release', '--out', app, source],
                        cwd=folder, env=h['ENV'], capture_output=True, text=True)
    check(cp.returncode == 0, cp.stderr[-750:])
    return app


def probe(args, folder, name, text, case, shapes, selected):
    folder.mkdir()
    inputs = case['inputs']
    dims = [f"{key}: [{v['shape'][0]} {v['shape'][1]}]" for key,v in inputs.items() if 'shape' in v]
    apps = [build(c, folder/tag, text, dims) for tag,c in [('old', args.before), ('new', args.after)]]
    metas = [read(app.parent/'app.project/entry.metadata.json') for app in apps]
    def groups(m):
        return [p['private_map_phase']['column_reduction'] for p in m['numeric_phases']
                if (p.get('private_map_phase') or {}).get('column_reduction')]
    selections = list(map(groups, metas))
    print(name, [len(group) for group in selections], selected, flush=True)
    check(not selections[0] and bool(selections[1]) == selected, (name, 'selection', selections))
    rec = dict(plans=selections, source=sha(folder/'new/experiment.mec'),
               apps=list(map(sha, apps)), checks=[])
    for mode in ('regular', 'zero', 'signed', 'malformed', 'overflow'):
        path = folder/'input'
        def encode(key):
            v = inputs[key]
            if 'u64' in v:
                return f"{key} {0 if mode=='zero' else v['u64']}\n"
            r,c = v['shape']
            data = v['values'][:]
            if mode == 'signed':
                data = [-0.0 if i%3 else 0. for i in range(len(data))]
            if mode == 'overflow':
                data[-1] = 2.0**1023
            return f"{key} {r+int(mode=='malformed')} {c} " + ' '.join(map(str,data)) + '\n'
        path.write_text(''.join(map(encode, ports(metas[1]))))
        def run(app, lane):
            return subprocess.run([app, path, lane, '0'], env=h['ENV'], capture_output=True)
        old = run(apps[0], 'entry')
        for lane in ('entry','whole'):
            new = run(apps[1], lane)
            check((new.returncode,new.stdout)==(old.returncode,old.stdout),
                  (name, mode, lane, old.stderr[-250:], new.stderr[-250:]))
        check((old.returncode != 0) if mode == 'malformed' else
              (mode == 'overflow' or old.returncode == 0), (mode,old.stderr[-400:]))
        if mode == 'regular':
            words = iter(old.stdout.split())
            expected = iter(case['expected'])
            for r,c in shapes:
                check([int(next(words)),int(next(words))] == [r,c], 'output shape')
                for i in range(r*c):
                    check(struct.pack('d', float(next(words))) == struct.pack('d', next(expected)),
                          (name, 'scalar mismatch', i))
            check(next(words,None) is None and next(expected,None) is None, 'output length')
        rec['checks'].append(dict(mode=mode, status=old.returncode, input=sha(path),
                                  output=hashlib.sha256(old.stdout).hexdigest()))
    return rec


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    for name in ('before', 'after', 'out'):
        p.add_argument('--'+name, type=Path, required=True)
    args = p.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        results = {name: probe(args, Path(tmp)/name, name, *data) for name,*data in cases()}
    h['write'](args.out, results)
