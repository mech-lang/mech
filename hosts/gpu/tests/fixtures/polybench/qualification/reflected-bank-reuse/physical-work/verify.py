"""Verify original output streams, native Objects, worker provenance and completed stores."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tarfile
import tempfile

def digest(data):
    return hashlib.sha256(data).hexdigest()

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--replay', action='store_true', help='execute captured Darwin arm64 workers')
    args = parser.parse_args()
    here = Path(__file__).resolve().parent
    with tarfile.open(here / 'raw.tar.gz', 'r:gz') as tar:
        raw = {m.name:tar.extractfile(m).read() for m in tar if m.isfile()}
    manifest = json.loads(raw.pop('MANIFEST.json'))
    assert {k:digest(v) for k,v in raw.items()} == manifest
    read = lambda path: json.loads(raw[path])
    names = ('original','decoded')
    review = 'reflected-phase/review'
    shapepath = review+'/shape-witness'
    prior = 'bank-qualification/durbin-pre-banks'
    score = 'reflected-phase/verified-bank-score'
    work = 'reflected-phase/verified-bank'
    receipts = json.loads((here/'qualification.json').read_bytes())
    build = read('build-receipt.json')
    assert build['source_commit']=='cedade075f3ea8f839733e3e4d594aa2c98352f3'
    assert build['compiler_sha256']==receipts['compiler_sha256'] and build['previous_compiler_sha256']==receipts['prior_sha256']
    for name,sha in build['source_hashes'].items():
        assert digest(raw['repo/'+name])==sha
    checked_runs = 0
    replayed = 0
    def replay(actor, argv, stdin, stdout, stderr):
        nonlocal replayed
        if not args.replay:
            return
        with tempfile.TemporaryDirectory() as t:
            exe = Path(t)/'actor'
            exe.write_bytes(raw[actor])
            exe.chmod(0o700)
            result = subprocess.run([str(exe), *argv], input=stdin, capture_output=True, check=True)
            assert result.stdout==stdout and result.stderr==stderr,actor
            replayed += 1
    def trace(folder, case, form, compiler):
        nonlocal checked_runs
        evidence=read(folder+'/evidence.json')
        row=evidence['cases'][case+'/'+form]
        prefix=folder+'/'+case+'/'+form+'/'
        assert digest(raw[prefix+'entry.o'])==row['object_sha256']
        assert digest(raw[prefix+'worker'])==row['worker_sha256']
        assert evidence['compiler_sha256']==compiler
        program = 'repo/hosts/gpu/tests/fixtures/polybench/durbin.mec' if case=='mini' else folder+'/reflected.mec'
        assert digest(raw[program])==row['source_sha256']
        replay(prefix+'worker',[],raw[prefix+'scenarios.input'],raw[prefix+'execute.stdout'],raw[prefix+'execute.stderr'])
        runs={}
        for line in raw[prefix+'execute.stdout'].decode().splitlines():
            event,name,*parts=line.split()
            r = runs.setdefault(name,{'status':None, 'shapes':[], 'outputs':[], 'sites':{}})
            if event=='out':
                r['outputs'].extend(parts[2:]);r['shapes'].append(list(map(int,parts[:2])))
            elif event=='site':
                r['sites'][parts[0]]=list(map(int,parts[1:]))
            else:
                r[event]=list(map(int,parts))
        assert set(runs)==set(row['trials']) and len(runs)==10
        for label,r in runs.items():
            saved=row['trials'][label]
            for k in ('status','shapes','storage','sites'):
                assert r[k]==saved[k],(prefix,label,k)
            if label=='late-failure':
                assert not r['outputs'] and r['status']==[0x19401,49]
            else:
                assert r['status']==[0,0] and len(r['outputs'])==saved['cells']
                assert digest(bytes.fromhex(''.join(r['outputs'])))==saved['liveout_sha256']
        checked_runs += len(runs)
        return runs,read(prefix+'entry.metadata.json')
    def equal_controls(a,b):
        for label in a:
            for key in ('status','outputs','shapes'):
                assert a[label][key]==b[label][key],(label,key)
    for kind,size in [('mini',40),('generic',7)]:
        for form in names:
            old,_=trace(prior,kind,form,receipts['prior_sha256'])
            compiled,_=trace(score,kind,form,receipts['compiler_sha256'])
            observed,meta=trace(work,kind,form,receipts['compiler_sha256'])
            equal_controls(old,compiled);equal_controls(compiled,observed)
            phase,=meta['numeric_phases']
            mapping,=phase['reflected_maps']
            site=str(mapping['site'])
            for label,r in observed.items():
                n=int(label[7:]) if label.startswith('prefix-') else 3 if label=='shared-borrowed' else size
                assert r['sites'].get(site,[0]*9)[5]==n*(n+1)//2-(n>0)
            assert old['original']['storage']==([40,20288,320,0,1024] if size==40 else [7,440,56,0,128])
            assert compiled['original']['storage']==[1,size*8,size*8,0,size*8]
    for variant in ('minus','foreign','cold-first'):
        for form in names:
            old,_=trace(shapepath+'/baseline-'+variant,'generic',form,receipts['prior_sha256'])
            updated,meta=trace(shapepath+'/verified-'+variant,'generic',form,receipts['compiler_sha256'])
            equal_controls(old,updated)
            admitted=[(p['header'],m['site']) for p in meta['numeric_phases'] for m in p.get('reflected_maps',[])]
            r=updated['original']
            if variant=='foreign':
                assert not admitted and r['storage']==old['original']['storage']==[7,440,56,0,128]
            else:
                ((header,site),)=admitted
                assert r['sites'][str(site)][5]==(20 if variant=='cold-first' else 27)
                assert r['storage']==([2,120,56,0,120] if variant=='cold-first' else [1,56,56,0,56])
                if variant=='cold-first':
                    assert r['sites'][str(header)][6]==2 and updated['prefix-2']['sites'].get(str(site),[0]*9)[5]==0
    for form in names:
        base='phase-diagnostics/b0-work/durbin/'+form+'-'
        cand='reflected-phase/verified-work/durbin/'+form+'-'
        score_file=raw[cand+'score/entry.o']
        assert score_file==raw['reflected-phase/probe-work/durbin/'+form+'-score/entry.o']==raw[score+'/mini/'+form+'/entry.o']
        assert raw[base+'score/entry.o']==raw[prior+'/mini/'+form+'/entry.o']
        controls=[]
        for prefix in [base+'score/',base+'work/',cand+'score/',cand+'work/']:
            output,errs=raw[prefix+'run.stdout'],raw[prefix+'run.stderr']
            replay(prefix+'worker',[],b'',output,errs)
            controls.append(output.splitlines()[:-1])
        assert all(x==controls[0] for x in controls)
        assert b'work 86 39 19968 0 0 0 0 0 1024 1024' in raw[base+'work/run.stderr'].splitlines()
        assert b'heap_totals 1 320 320 0 320 320' in raw[cand+'work/run.stderr'].splitlines()
        assert b'work 53 0 0 0 0 0 819 0 320 320' in raw[cand+'work/run.stderr'].splitlines()
        ap=review+'/verified-all-pivots/'
        meta=read(work+'/mini/'+form+'/entry.metadata.json')
        ports={bytes.fromhex(x['name'].removeprefix('mech-source-input-')).decode():x['input_offset'] for x in meta['inputs']}
        phase,=meta['numeric_phases'];mapping,=phase['reflected_maps']
        argv=list(map(str,[phase['header'],mapping['site'],*[ports[k] for k in ('r','y','n')]]))
        replay(ap+form+'-worker',argv,b'',raw[ap+form+'.stdout'],raw[ap+form+'.stderr'])
        records=[line.split() for line in raw[ap+form+'.stdout'].decode().splitlines()]
        assert [int(x[0]) for x in records[:42]]==list(range(42)) and len(records)==44
        assert len([x for x in records if x[1]=='true'])==1
        assert records[-1][0]=='40'
        for extent,shared,seen,expected in records:
            n=min(40,int(extent))
            assert int(seen)==int(expected)==n*(n+1)//2-(n>0)
    assert b'1 passed; 0 failed' in raw[review+'/verified-tests.log']
    assert b'12 passed; 0 failed' in raw[review+'/native-tests.log']
    print(f'Verified {len(manifest)} raw files, {checked_runs} standard and transfer calls, 88 cutoff calls, 8 source-attribution executions, 13 passing test records, {replayed} native worker replays.')
if __name__=='__main__':
    main()
