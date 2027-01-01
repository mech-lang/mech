"""Placement and first-write fallback for a nonlinear causal filter."""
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

proofs = runpy.run_path(str(Path(__file__).resolve().parents[1] /
                            'test-polybench-proof-transfer.py'))
template = next(text for name, _, text, *_ in proofs['independent']() if name == 'causal-energy')


def trial(args, root, n):
    folder = root/str(n)
    folder.mkdir()
    code = template.replace('23', str(n))
    apps = [build(cli, folder/tag, code, []) for tag,cli in [('old', args.before), ('new', args.after)]]
    old, new = [read(app.parent/'app.project/entry.metadata.json') for app in apps]
    before, after = [list(proofs['find'](m, 'unseeded_ordered_solve')) for m in [old, new]]
    check(before and before == after, 'changed numerical schedule')
    expected = ('compact-native-inline-wide' if 128 < n <= 512 else
                'compact-native-inline-dense-output' if 512 < n <= 1024 else None)
    check(new.get('host_result_tier') == expected and (sha(apps[0]) != sha(apps[1])) == bool(expected),
          ('selection', n, new.get('host_result_tier')))
    rec = dict(source=sha(folder/'new/experiment.mec'), apps=list(map(sha,apps)),
               cells=n, tier=expected, reservation=new.get('result_reservation'), checks=[])
    path = folder/'input'
    coeff = [((i*7+1)%15-7)/256 for i in range(n*n)]
    signal = [((i*11+3)%31-15)/16 for i in range(n)]
    text = ' '.join(map(str,coeff))
    for mode in ['complete', 'same-first', 'empty', 'partial', 'late-infinity', 'too-many']:
        seed = [0.25] * n
        if mode == 'same-first':
            seed[0] = (signal[0]*signal[0])*coeff[0]
        samples = signal.copy()
        if mode == 'late-infinity':
            samples[n-2] = float('inf')
        length = {'empty':0,'partial':n-2,'too-many':n+1}.get(mode,n)
        path.write_text(f'filter {n} {n} {text}\nwaveform {n} 1 ' + ' '.join(map(str,samples)) +
                        f'\ninitial {n} 1 ' + ' '.join(map(str,seed)) + f'\nlength {length}\n')

        def run(app,lane):
            p = subprocess.run([app,path,lane,'0'],capture_output=True,env=h['ENV'])
            return p.returncode, p.stdout, p.stderr if p.returncode else b''
        reference = run(apps[0],'entry')
        for lane in ['entry','whole']:
            check(run(apps[1],lane) == reference, ('changed output or error', n, mode, lane))
        status, raw, error = reference
        if mode == 'too-many':
            check(status != 0, 'invalid extent accepted')
        elif mode != 'late-infinity':
            check(status == 0, (n,mode,error))
            expected_values = seed.copy()
            for i in range(length):
                mixed = proofs['dot'](expected_values[:i],coeff[i*n:i*n+i]) + samples[i]
                expected_values[i] = (mixed*mixed)*coeff[i*n+i]
            words = raw.split()
            check(list(map(int,words[:2])) == [n,1] and len(words) == n+2, 'shape')
            check(all(struct.pack('d',float(a)) == struct.pack('d',b)
                      for a,b in zip(words[2:],expected_values)), (mode,'ordered result'))
        rec['checks'].append(dict(mode=mode,status=status,input=sha(path),error=error.decode(),
                                  output=hashlib.sha256(raw).hexdigest()))
    print(n, expected, flush=True)
    return rec


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    for name in ('before','after','old-build','new-build','out'):
        p.add_argument('--'+name, type=Path, required=True)
    args = p.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        proof = placements(args,root,same_object=False)
        rows = [trial(args,root,n) for n in [23,137,302,515,1027]]
        h['write'](args.out,dict(placement=proof,transfer=rows))
