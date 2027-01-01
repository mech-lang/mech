"""Reconstruct the adjacent stack map evidence from native actors, raw values and compiler output."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import runpy
import subprocess
import tarfile
import tempfile


def digest(data):
    return hashlib.sha256(data).hexdigest()


def traces(data):
    states = {}
    for line in data.splitlines():
        tag, label, *fields = line.decode().split()
        row = states.setdefault(label, {'shapes':[], 'words':[], 'sites':{}})
        if tag == 'out':
            row['shapes'].append(list(map(int, fields[:2])))
            row['words'].extend(fields[2:])
        elif tag == 'site':
            row['sites'][fields[0]] = list(map(int, fields[1:]))
        else:
            row[tag] = list(map(int, fields))
    return states


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--replay', action='store_true', help='Run the archived arm64 macOS workers')
    args = parser.parse_args()
    here = Path(__file__).resolve().parent
    with tempfile.TemporaryDirectory() as tmp:
        dest = Path(tmp)
        with tarfile.open(here/'raw.tar.gz') as tar:
            for member in tar:
                assert member.isfile() and not Path(member.name).is_absolute() and '..' not in Path(member.name).parts
                path = dest/member.name
                path.parent.mkdir(parents=True, exist_ok=True)
                with tar.extractfile(member) as stream:
                    path.write_bytes(stream.read())
                if member.mode & 0o111:
                    path.chmod(0o700)
        read = lambda name: json.loads((dest/name).read_bytes())
        manifest = read('MANIFEST.json')
        assert {str(p.relative_to(dest)):digest(p.read_bytes()) for p in dest.rglob('*') if p.is_file() and p.name!='MANIFEST.json'} == manifest
        q = read('qualification.json')
        assert (dest/'qualification.json').read_bytes() == (here/'qualification.json').read_bytes()
        source = read('frozen-source/receipt.json')
        assert source['compiler'] == q['compilers']
        for file, h in source['source'].items():
            assert digest((dest/'frozen-source'/file).read_bytes()) == h
        ref = runpy.run_path(str(dest/'witness/check.py'))
        actors = 0
        def replay(folder, stdin, stdout, stderr, argv=()):
            nonlocal actors
            if args.replay:
                p = subprocess.run([folder/'worker', *map(str,argv)], input=stdin, capture_output=True, check=True)
                assert p.stdout == stdout and p.stderr == stderr, (folder,argv)
                actors += 1
        reference_words = None
        prior = {}
        comparisons = 0
        bounded_calls = 0
        arith = {}
        for arm in ('previous','candidate'):
            scores = read('work-'+arm+'/report.json')
            suite = read('bank-'+arm+'/evidence.json')
            assert scores['compiler_sha256'] == q['compilers'][arm] == suite['compiler_sha256']
            for form in ('original','decoded'):
                for mode in ('score','work'):
                    folder = dest/('work-'+arm)/'gramschmidt'/(form+'-'+mode)
                    record = scores['cases']['gramschmidt'][form+'-'+mode]
                    assert digest((folder/'worker').read_bytes()) == record['worker_sha256']
                    assert digest((folder/'entry.o').read_bytes()) == record['object_sha256']
                    stdout,stderr = [(folder/f'run.{ext}').read_bytes() for ext in ['stdout','stderr']]
                    words = [x for x in stdout.splitlines() if x.startswith((b'shape ',b'f64 '))]
                    assert sum(x.startswith(b'f64 ') for x in words)==2100
                    if reference_words is None: reference_words=words
                    assert words == reference_words
                    expected = b'34 24736 0 0 16800 17312' if arm=='previous' else b'4 17056 0 0 16800 17056'
                    assert b'heap_totals '+expected in stderr.splitlines()
                    if mode=='work':
                        sites = {x.split()[1]:list(map(int,x.split()[2:])) for x in stderr.splitlines() if x.startswith(b'work ')}
                        assert sites[b'48'][6]==29
                        if arm=='candidate':
                            assert b'45' not in sites and sites[b'34'][5:7]==[600,30]
                        else:
                            assert sites[b'45'][:2]==[30,7680]
                    replay(folder,b'',stdout,stderr)
                for kind in ('mini','generic'):
                    folder=dest/('bank-'+arm)/kind/form
                    rec=suite['cases'][kind+'/'+form]
                    assert digest((folder/'worker').read_bytes())==rec['worker_sha256']
                    assert digest((folder/'entry.o').read_bytes())==rec['object_sha256']
                    input0=json.loads((folder/'inputs.json').read_bytes())
                    scenarios=ref['scenarios']('gramschmidt',input0)
                    stdout, stderr = [(folder/f'execute.{ext}').read_bytes() for ext in ['stdout','stderr']]
                    state=traces(stdout)
                    replay(folder,(folder/'scenarios.input').read_bytes(),stdout,stderr)
                    for name,data,_,fails in scenarios:
                        row=state[name]
                        assert (row['status'][0]!=0)==fails and row['status']==rec['trials'][name]['status']
                        if fails:
                            assert row['status']==[103425,26] and not row['words'] and not row['shapes']
                        else:
                            expected=ref['output_gram'](data)
                            assert all(math.isclose(ref['number'](w),v,rel_tol=1e-10,abs_tol=1e-9) for w,v in zip(row['words'],expected,strict=True))
                            assert digest(bytes.fromhex(''.join(row['words'])))==rec['trials'][name]['liveout_sha256']
                        k=(form,kind,name)
                        if arm=='previous':
                            prior[k]=row
                        else:
                            for field in ('status','shapes','words'):assert row[field]==prior[k][field]
                            completed=row['sites'].get('34',[0]*9)[6]
                            assert prior[k]['storage'][0]-row['storage'][0]==completed
                            assert prior[k]['storage'][1]-row['storage'][1]==completed*(256 if kind=='mini' else 64)
                            assert row['sites'].get('34',[0]*9)[5]==completed*(20 if kind=='mini' else 6)
                            comparisons+=1
                    for slots,cap in [(0,0),(1,256),(2,8192),(3,16384),(64,262144)]:
                        name=f'{arm}-{kind}-{form}-{slots}'
                        bounded=dest/'bounded'
                        stream=(bounded/(name+'.stdout')).read_bytes()
                        curr=traces(stream)
                        assert all(v['sites'].get('34',[0]*9)[6]==0 for v in curr.values())
                        assert all((v['status']==[0,0])==(slots==64) and bool(v['words'])==(slots==64) for v in curr.values())
                        assert curr['original']==curr['retry']
                        if arm=='previous': prior[kind,form,slots]=curr
                        else: assert curr==prior[kind,form,slots]
                        replay(folder,(bounded/f'{kind}-{form}.input').read_bytes(),stream,(bounded/(name+'.stderr')).read_bytes(),(cap,slots))
                        bounded_calls+=len(curr)
                folder=dest/('bank-'+arm)/'mini'/form
                prefix=dest/'arithmetic-rollback'
                stdout=(prefix/(arm+'-'+form+'.stdout')).read_bytes()
                state=traces(stdout)
                assert state['finite']==state['retry']
                for label,row in state.items():
                    k=(form,label)
                    if arm=='previous': arith[k]=row
                    else:
                        for field in ('status','shapes','words'):assert row[field]==arith[k][field]
                        assert row['sites']['34'][6]==2
                        assert row['sites'].get('48',[0]*9)[6]==int(label in ('finite','retry'))
                        count=sum(not math.isfinite(ref['number'](w)) for w in row['words'])
                        assert count=={'finite':0,'retry':0,'late-overflow':21,'zero-norm':608}[label]
                replay(folder,(prefix/'scenarios.input').read_bytes(),stdout,b'')
        assert comparisons==40 and bounded_calls==80
        print(f'{len(manifest)} verified archive files. Both source forms, 2,100 strict-comparison words, 34→4 requests, 24,736→17,056 allocated bytes, 30 stack maps, 600 cells, 29 projection transitions.')
        print(f'{comparisons} paired independent-reference/rollback scans, {bounded_calls} bounded calls, 16 arithmetic boundary/retry calls. Replayed {actors} native actor invocations.')


if __name__ == '__main__':
    main()
