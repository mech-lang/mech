"""Test the terminal full-write proof, owner placement and refusal behavior."""
import argparse
import hashlib
from pathlib import Path
import runpy
import struct
import subprocess
import tempfile

from scale_run import check, h, read, sha
from test_result_tiers import placements
from test_staged_reductions import build

structured = runpy.run_path(str(Path(__file__).resolve().parents[1] /
                                'numeric-transfer/generality.py'))['structured']


def trial(args, folder, n, unit, declared, reject):
    folder.mkdir()
    _, code, inputs, expected, shapes = structured(n, reject, unit)
    config = []
    for name, spec in inputs.items():
        if isinstance(spec, dict) and 'shape' in spec:
            r, c = spec['shape']
            if declared:
                code = code.replace(name+'<[f64]>',f'{name}<[f64]:{r},{c}>')
            else:
                config.append(f'{name}: [{r} {c}]')
    apps = [build(cli, folder/tag, code, config)
            for tag,cli in [('old',args.before),('new',args.after)]]
    before, after = [read(app.parent/'app.project/entry.metadata.json') for app in apps]
    check(before.get('triangular_products') == after.get('triangular_products'), 'different math')
    selected = not reject and len(expected)*8 <= 8192
    check(('result_reservation' in after) == selected, ('placement',n,unit,declared,reject))
    check((sha(apps[0]) != sha(apps[1])) == selected, 'affected application')
    rec = dict(n=n,unit=unit,declared=declared,reject=reject,apps=list(map(sha,apps)),
               source=sha(folder/'new/experiment.mec'), reservation=after.get('result_reservation'),
               tier=after.get('host_result_tier'), checks=[])
    path = folder/'values'
    for mode in ('ordinary','signed-zero','late-infinity','overflow','wrong-range','wrong-shape'):
        def encode(name, spec):
            if isinstance(spec, float):
                return f'{name} {spec}'
            if 'u64' in spec:
                return f'{name} {n+1 if mode=="wrong-range" else n}'
            r,c = spec['shape']
            values = spec['values'].copy()
            if mode == 'signed-zero':
                values = [0.0 if j%3 else -0.0 for j in range(len(values))]
            if name == 'stream':
                if mode == 'late-infinity':
                    values[-1] = float('inf')
                if mode == 'overflow':
                    values[0] = 2.0**1023
                    values[-1] = -(2.0**1023)
                if mode == 'wrong-shape':
                    r += 1
            if mode == 'overflow' and name == 'kernel':
                values[n-1] = 2.0**1023
            return f'{name} {r} {c} ' + ' '.join(map(str,values))
        path.write_text(''.join(encode(k,v)+'\n' for k,v in inputs.items()))

        def run(app, lane):
            p = subprocess.run([app,path,lane,'0'],capture_output=True,env=h['ENV'])
            return p.returncode, p.stdout, p.stderr if p.returncode else b''
        old = run(apps[0], 'entry')
        for lane in ['entry','whole']:
            new = run(apps[1],lane)
            check(old == new, ('status, output or origin', mode, old[2], new[2]))
        check(old[0] == 0 if mode in ('ordinary','signed-zero') else
              old[0] != 0 if mode.startswith('wrong-') else True, (mode,old[2]))
        if mode == 'ordinary':
            words = old[1].split()
            check(list(map(int,words[:2])) == shapes[0], 'result extent')
            check(len(words) == len(expected)+2 and all(
                struct.pack('d',float(a)) == struct.pack('d',b)
                for a,b in zip(words[2:],expected)), 'independent ordered result')
        rec['checks'].append(dict(mode=mode,input=sha(path),status=old[0],
                                  error=old[2].decode(),output=hashlib.sha256(old[1]).hexdigest()))
    print(n,unit,declared,reject,rec['tier'],flush=True)
    return rec


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    for arg in ('before','after','old-build','new-build','out'):
        parser.add_argument('--'+arg, type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        proof = placements(args,root,same_object=False)
        cases = [(15,False,False), (35,True,False), (111,False,False),
                 (207,True,False), (32,False,True)]
        rows = [trial(args, root/f'{n}-{unit}',n,unit,declared,reject)
                for n,declared,reject in cases for unit in (True,False)]
        h['write'](args.out,dict(placement=proof,transfer=rows))
