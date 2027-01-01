"""Verify full ordinary/equivalent physical program and counted ARM64 load/store evidence."""
from pathlib import Path
import argparse,hashlib,json,re,subprocess,sys,tarfile,tempfile
p=argparse.ArgumentParser(description=__doc__);p.add_argument('--replay',action='store_true');opts=p.parse_args();base=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest();read=lambda p:json.loads(p.read_bytes())
replays=0
def replay(actor,stdout,stderr,stdin=None,argv=()):
    global replays
    if not opts.replay:return
    q=subprocess.run([actor,*map(str,argv)],input=stdin,capture_output=True,check=True)
    assert q.stdout==stdout and q.stderr==stderr,(actor,argv)
    replays+=1
with tempfile.TemporaryDirectory() as tmp:
    d=Path(tmp)
    with tarfile.open(base/'raw.tar.gz') as tar:
        for m in tar:
            n=Path(m.name);assert m.isfile() and not n.is_absolute() and '..' not in n.parts
            dst=d/n;assert not dst.exists();dst.parent.mkdir(parents=True,exist_ok=True)
            dst.write_bytes(tar.extractfile(m).read());dst.chmod(0o700 if m.mode&0o111 else 0o600)
    files=read(d/'MANIFEST.json');assert files=={str(v.relative_to(d)):sha(v.read_bytes()) for v in d.rglob('*') if v.is_file() and v.name!='MANIFEST.json'}
    src=read(base/'sources.json');assert all(files['compiler/'+k]==v for k,v in src['files'].items())
    subprocess.run([sys.executable,d/'physical.py'],cwd=d,check=True)
    assert read(d/'qualification.json')==read(base/'qualification.json')
    states={}
    for arm,pair,frames in [('previous','baseline-linked-counts','full-baseline'),('candidate','candidate-counts','full-candidate')]:
        totals=read(d/frames/'receipt.json')['forms'];blocks=read(d/pair/'workload.json')['forms']
        assert totals['original']==totals['decoded'] and blocks['original']==blocks['decoded']
        for form in ('original','decoded'):
            for key in ('work','score'):
                f=d/('work-'+arm)/'gramschmidt'/(form+'-'+key)
                w=read(d/('work-'+arm)/'report.json')['cases']['gramschmidt'][form+'-'+key]
                assert sha((f/'entry.o').read_bytes())==w['object_sha256']
                replay(f/'worker',(f/'run.stdout').read_bytes(),(f/'run.stderr').read_bytes())
            for size in ('mini','generic'):
                f=d/('bank-'+arm)/size/form
                evidence=read(d/('bank-'+arm)/'evidence.json')['cases'][size+'/'+form]
                assert sha((f/'worker').read_bytes())==evidence['worker_sha256']
                for slots,cap in [(0,0),(1,256),(2,8192),(3,16384),(64,262144)]:
                    h=d/'bounded';n=f'{arm}-{size}-{form}-{slots}'
                    replay(f/'worker',(h/(n+'.stdout')).read_bytes(),(h/(n+'.stderr')).read_bytes(),(h/f'{size}-{form}.input').read_bytes(),(cap,slots))
                if size=='mini':
                    h=d/'arithmetic-rollback';replay(f/'worker',(h/f'{arm}-{form}.stdout').read_bytes(),b'',(h/'scenarios.input').read_bytes())
            for path in [d/pair/form]+[d/frames/form/n for n in totals[form]]:
                counts=read(path/'counts.json')
                assert counts['consecutive_identical_calls']==2
                assert sha((path/'counted').read_bytes())==counts['instrumented_worker_sha256']
                assert counts['untouched_text_outside_sites'] and counts['both_calls_match_uninstrumented_stdout']
                stream=(path/'counted.stderr').read_bytes();observed={int(i):int(n) for i,n in re.findall(rb'site (\d+) (\d+)',stream)}
                assert all(observed[i]==row['hits_two_calls']==2*row['hits_per_call'] for i,row in enumerate(counts['sites']))
                if path.parent.parent.name==frames:
                    from collections import Counter
                    c=Counter()
                    for row in counts['sites']:c[row['group']]+=row['hits_per_call']
                    assert c==totals[form][path.name]['dynamic']
                replay(path/'counted',(path/'counted.stdout').read_bytes(),stream)
        allcounts={}
        for f in totals['original'].values():
            for k,n in f['dynamic'].items():allcounts[k]=allcounts.get(k,0)+n
        states[arm]=allcounts
        expected=[139,259] if arm=='previous' else [121,230]
        assert [(v['instructions'],v['reaches_per_call']) for v in blocks['original']['blocks']]==[(n,196) for n in expected]
    assert states['previous']=={'load/GPR':21516,'load/vector':2459,'store/GPR':6208,'store/vector':316}
    assert states['candidate']=={'load/GPR':11846,'load/vector':2571,'store/GPR':6239,'store/vector':428}
    strict=read(d/'strict-control.json');assert strict['loop_body_instructions']==173 and strict['memory']=={'load':46,'store':25}
    print(f"{len(files)} file hashes, both artifact forms, complete live-outs, exact rollback/source work, both counted vector blocks, full caller and callee frame loads/stores verified.")
    if opts.replay:print(f"{replays} linked native counter, fixture, bounded and exceptional worker runs reproduced.")
