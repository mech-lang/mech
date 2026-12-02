"""Verify the checked projection ranges, rollback traffic and native outputs, with optional worker replay."""
from pathlib import Path
import argparse,hashlib,json,math,runpy,subprocess,sys,tarfile,tempfile
p=argparse.ArgumentParser(description=__doc__);p.add_argument('--replay',action='store_true');args=p.parse_args()
d=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()
def states(buf):
    out={}
    for line in buf.splitlines():
        tag,label,*v=line.decode().split()
        row=out.setdefault(label,{'words':[],'shapes':[],'sites':{}})
        if tag=='out':row['shapes'].append(list(map(int,v[:2])));row['words']+=v[2:]
        elif tag=='site':row['sites'][v[0]]=list(map(int,v[1:]))
        else:row[tag]=list(map(int,v))
    return out
with tempfile.TemporaryDirectory() as tmp:
    t=Path(tmp)
    with tarfile.open(d/'raw.tar.gz') as ar:
        for ent in ar:
            assert ent.isfile() and not Path(ent.name).is_absolute() and '..' not in Path(ent.name).parts
            path=t/ent.name;path.parent.mkdir(parents=True,exist_ok=True)
            with ar.extractfile(ent) as data:path.write_bytes(data.read())
            if ent.mode&0o111:path.chmod(0o700)
    read=lambda n:json.loads((t/n).read_bytes())
    manifest=read('MANIFEST.json')
    assert {str(p.relative_to(t)):sha(p.read_bytes()) for p in t.rglob('*') if p.is_file() and p.name!='MANIFEST.json'}==manifest
    src=json.loads((d/'source.json').read_bytes())
    assert all(manifest['compiler/'+p]==v for p,v in src['source'].items())
    q=read('qualification.json');assert (d/'qualification.json').read_bytes()==(t/'qualification.json').read_bytes()
    ref=runpy.run_path(str(t/'witness/check.py'))
    replays=0
    def replay(directory,stdin,stdout,stderr,argv=()):
        global replays
        if args.replay:
            x=subprocess.run([directory/'worker',*map(str,argv)],input=stdin,capture_output=True,check=True)
            assert x.stdout==stdout and x.stderr==stderr,(directory,argv)
            replays+=1
    old={};basewords=None;bounded=0;arithmetic=0
    for arm in ('previous','candidate'):
        report=read('work-'+arm+'/report.json');bank=read('bank-'+arm+'/evidence.json')
        assert report['compiler_sha256']==bank['compiler_sha256']==src['baseline_compiler' if arm=='previous' else 'candidate_compiler']
        for form in ('original','decoded'):
            for mode in ('score','work'):
                base=t/('work-'+arm)/'gramschmidt'/(form+'-'+mode)
                rec=report['cases']['gramschmidt'][form+'-'+mode]
                assert sha((base/'worker').read_bytes())==rec['worker_sha256'] and sha((base/'entry.o').read_bytes())==rec['object_sha256']
                stdout,stderr=[(base/('run.'+v)).read_bytes() for v in ('stdout','stderr')]
                words=[v for v in stdout.splitlines() if v.startswith((b'shape ',b'f64 '))]
                if basewords is None:basewords=words
                assert words==basewords and sum(v.startswith(b'f64 ') for v in words)==2100
                if mode=='work':
                    raw={v.split()[1]:list(map(int,v.split()[2:])) for v in stderr.splitlines() if v.startswith(b'work ')}
                    assert raw[b'48'][6]==29 and raw[b'171'][5]==8120
                    assert raw[b'171'][3]==0 and (raw[b'48'][3],*raw[b'48'][9:12])==((64960,0,0,0) if arm=='previous' else (0,1120,29,27))
                    assert raw[b'84'][3]==4640 and raw[b'34'][6]==30
                assert b'heap_totals 4 17056 0 0 16800 17056' in stderr.splitlines()
                replay(base,b'',stdout,stderr)
            for kind,rows,cols in [('mini',20,30),('generic',6,4)]:
                base=t/('bank-'+arm)/kind/form
                rec=bank['cases'][kind+'/'+form]
                assert sha((base/'worker').read_bytes())==rec['worker_sha256'] and sha((base/'entry.o').read_bytes())==rec['object_sha256']
                inp=json.loads((base/'inputs.json').read_bytes());buf=(base/'execute.stdout').read_bytes()
                replay(base,(base/'scenarios.input').read_bytes(),buf,(base/'execute.stderr').read_bytes())
                observations=states(buf)
                for name,data,_,fail in ref['scenarios']('gramschmidt',inp):
                    row=observations[name]
                    assert row['status']==rec['trials'][name]['status']
                    if fail: assert row['status']==[103425,26] and not row['words'] and not row['shapes']
                    else:
                        expected=ref['output_gram'](data)
                        assert all(math.isclose(ref['number'](word),v,abs_tol=1e-9,rel_tol=1e-10) for word,v in zip(row['words'],expected,strict=True))
                    k=(name,kind,form)
                    if arm=='previous':old[k]=row
                    else:
                        for tag in ('words','shapes','status','storage'):assert old[k][tag]==row[tag]
                        assert row['sites'].get('48',[0]*11)[3]==0
                        assert row['sites'].get('48',[0]*11)[10]==row['sites'].get('48',[0]*11)[6]
                        assert row['sites'].get('171',[0]*9)[3]==0
                for slots,cap in [(0,0),(1,256),(2,8192),(3,16384),(64,262144)]:
                    n=f'{arm}-{kind}-{form}-{slots}';folder=t/'bounded';stream=(folder/(n+'.stdout')).read_bytes()
                    out=states(stream)
                    for v in out.values():
                        assert (v['status']==[0,0])==(slots==64)
                        assert (bool(v['words']))==(slots==64)
                    key=(kind,form,slots)
                    comparable={label:[v[k] for k in ('status','words','shapes','storage')] for label,v in out.items()}
                    if arm=='previous':old[key]=comparable
                    else:assert comparable==old[key]
                    replay(base,(folder/f'{kind}-{form}.input').read_bytes(),stream,(folder/(n+'.stderr')).read_bytes(),(cap,slots))
                    bounded+=len(out)
            base=t/('bank-'+arm)/'mini'/form;folder=t/'arithmetic-rollback';stream=(folder/f'{arm}-{form}.stdout').read_bytes()
            out=states(stream);assert out['finite']==out['retry']
            for k,v in out.items():
                key=(form,k)
                if arm=='previous':old[key]=v
                else:
                    for tag in ('status','words','shapes','storage'):assert v[tag]==old[key][tag]
                    assert v['sites'].get('48',[0]*9)[3]=={'finite':4480,'late-overflow':8320,'zero-norm':0,'retry':4480}[k]
                arithmetic+=1
            replay(base,(folder/'scenarios.input').read_bytes(),stream,b'')
    identity=read('final-identity/receipt.json')
    assert identity['admission_driver']==src['candidate_compiler'] and identity['joined_driver']==src['joined_driver']
    for item in identity['artifacts']:
        for key in ['entry.o','entry.metadata.json']:
            assert sha((t/item['base_dir']/key).read_bytes())==item[key]==sha((t/'final-identity'/item['base_dir']/key).read_bytes())
    assert len(identity['artifacts'])==16
    for arm in ['previous','candidate']:
        variants=read('variants-'+arm+'/receipt.json')
        for sample,forms in variants['sources'].items():
            for form,row in forms.items():
                folder=t/('variants-'+arm)/sample/form
                assert sha((folder/'entry.o').read_bytes())==row['object']
                raw=(folder/'run.stdout').read_bytes()
                assert sha(b'\n'.join(x for x in raw.splitlines() if x.startswith(b'f64 ')))==row['outputs']
                replay(folder,b'',raw,(folder/'run.stderr').read_bytes())
                if arm=='candidate':
                    assert row['outputs']==read('variants-previous/receipt.json')['sources'][sample][form]['outputs']
                    if sample=='skip-pivot':assert [row[k] for k in ['proof_site','reads','reuse']]==[62,1620,25]
                    else:assert row['proof_site'] is None
    assert bounded==80 and arithmetic==16
    subprocess.run([sys.executable,t/'physical.py'],check=True,stdout=subprocess.DEVNULL)
    assert (t/'qualification.json').read_bytes()==(d/'qualification.json').read_bytes()
    print(f'Verified {len(manifest)} files; 29 finite range certificates, 1,120 integer input inspections, 27 source-carried bound reuses, no A journal on normal MINI; 8,320 B combined save/restore on late overflow. All source and decoded output words, 40 paired shape/alias/retry comparisons, {bounded} bounded calls and {arithmetic} arithmetic cases agreed. Native worker invocations replayed: {replays}.')
