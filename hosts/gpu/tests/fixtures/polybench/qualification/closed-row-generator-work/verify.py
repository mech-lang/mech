"""Validate the raw source/decoded row-generator physical and correctness evidence."""
from pathlib import Path
import argparse,hashlib,json,struct,subprocess,tarfile,tempfile
def sha(b):return hashlib.sha256(b).hexdigest()
def f64_reference(stream,ports,h,w,variant):
    records={}
    unpack=lambda bits:struct.unpack('>d',bytes.fromhex(bits.decode()))[0]
    for line in stream.splitlines():
        data=iter(line.split());label=next(data).decode()
        if label not in ('normal','changed','impulse','retry'):continue
        row=[]
        params={}
        for key in ports:
            if key=='frame':
                assert next(data)==b'-1'
                row=[unpack(next(data)) for _ in range(h*w)]
            else:params[key]=unpack(next(data))
        assert next(data,None) is None
        p1,p2,p3,p4,q1,q2=(params[n] for n in ('p1','p2','p3','p4','q1','q2'))
        output=[]
        for i in range(h):
            x=row[i*w:(i+1)*w]
            previous=older=last=0.
            first=[]
            for sample in x:
                y=p1*sample+p2*last+q1*previous+q2*older
                first.append(y);last,older,previous=sample,previous,y
            x=[row[j*w+i] for j in range(w)] if variant=='strided' else x
            next1=next2=next_y1=next_y2=0.
            second=[]
            for sample in reversed(x):
                y=p3*next1+p4*next2+q1*next_y1+q2*next_y2
                second.append(y);next2,next1,next_y2,next_y1=next1,sample,next_y1,y
            output.extend(struct.pack('>d',a-b if variant=='subtract' else a+b).hex() for a,b in zip(first,reversed(second)))
        records[label]=output
    return records
def run():
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--replay',action='store_true');args=ap.parse_args()
    here=Path(__file__).resolve().parent
    with tarfile.open(here/'raw.tar.gz') as tar:
        files={m.name:tar.extractfile(m).read() for m in tar if m.isfile()}
    assert {k:sha(v) for k,v in files.items() if k!='MANIFEST.json'}==json.loads(files['MANIFEST.json'])
    read=lambda name:json.loads(files[name])
    summary=read('qualified.json');reference=summary['compilers']['previous'];candidate=summary['compilers']['candidate']
    def replay(path,argv,stdin,stdout,stderr):
        if not args.replay:return
        with tempfile.TemporaryDirectory() as folder:
            exe=Path(folder)/'actor';exe.write_bytes(files[path]);exe.chmod(0o700)
            p=subprocess.run([str(exe),*argv],input=stdin,capture_output=True,check=True)
            assert p.stdout==stdout and p.stderr==stderr,path
    def parse(contents):
        rows={}
        for line in contents.decode().splitlines():
            tag,name,*words=line.split();row=rows.setdefault(name,{'words':[],'shape':[],'sites':{}})
            if tag=='out':row['shape'].append(list(map(int,words[:2])));row['words'].extend(words[2:])
            elif tag=='site':row['sites'][words[0]]=list(map(int,words[1:]))
            else:row[tag]=list(map(int,words))
        return rows
    source_outputs=None
    for arm in ['matched-previous-work','matched-candidate-work']:
        doc=read(arm+'/report.json')
        assert doc['compiler_sha256']==(reference if arm.startswith('matched-previous') else candidate)
        for form in ('original','decoded'):
            for mode in ('score','work'):
                prefix=arm+'/deriche/'+form+'-'+mode+'/'
                rec=doc['cases']['deriche'][form+'-'+mode]
                assert sha(files[prefix+'entry.o'])==rec['object_sha256'] and sha(files[prefix+'worker'])==rec['worker_sha256']
                replay(prefix+'worker',[],b'',files[prefix+'run.stdout'],files[prefix+'run.stderr'])
                data=files[prefix+'run.stdout'].splitlines()[:-1]
                if source_outputs is None:source_outputs=data
                else:assert data==source_outputs
                err=files[prefix+'run.stderr'].splitlines()
                if arm=='matched-previous-work':
                    assert b'heap_totals 666 795008 176128 131072 32768 111040' in err
                    if mode=='work':
                        for site in (191,356):
                            assert rec['source_work'][str(site)]['heap_copy_bytes']==88064
                else:
                    assert b'heap_totals 6 196608 0 0 32768 65536' in err
                    if mode=='work':
                        assert set(rec['source_work'])==set('none 35 193 194 200 358 359'.split())
                        for site in (35,200):
                            wanted=[1,32768,0,32768,0,4096,1]
                            assert any(x.split()[:2]==[b'work',str(site).encode()] and list(map(int,x.split()[2:9]))==wanted for x in err)
    baseline_refs={}
    for arm in ['matched-previous','matched-score','matched-work']:
        doc=read(arm+'/evidence.json')
        assert doc['compiler_sha256']==(reference if arm=='matched-previous' else candidate)
        for case,rec in doc['cases'].items():
            name,form=case.split('/');h,w=map(int,name.split('-')[0].split('x'))
            prefix=f'{arm}/{case}/'
            assert sha(files[f'{arm}/{name}/row.mec'])==rec['source_sha256']
            assert sha(files[prefix+'worker'])==rec['worker_sha256'] and sha(files[prefix+'entry.o'])==rec['object_sha256']
            stdin=files[prefix+'scenarios.input'];small=b'\n'.join([stdin.splitlines()[0],stdin.splitlines()[-1]])+b'\n'
            entry=read(prefix+'entry.metadata.json')
            ports=[bytes.fromhex(row['name'].removeprefix('mech-source-input-')).decode() for row in entry['inputs']]
            oracle=f64_reference(stdin,ports,h,w,name.split('-')[1])
            roots=entry.get('closed_row_generators',[])
            assert len(roots)==(1 if arm!='matched-previous' and 'strided' not in name else 0)
            for stream,argv,input in [('execute',[],stdin),('zero-capacity',['0','0'],small),('partial-capacity',[str(h*w*8),'1'],small),('roomy-capacity',['16384','1024'],small)]:
                out=files[prefix+stream+'.stdout'];err=files[prefix+stream+'.stderr'];replay(prefix+'worker',argv,input,out,err)
                rows=parse(out)
                keys=tuple((k,t['status'],t['words'],t['shape']) for k,t in rows.items())
                control=(case,stream)
                if arm=='matched-previous':baseline_refs[control]=keys
                else:assert keys==baseline_refs[control],(arm,case,stream)
                if stream=='execute':
                    for label,row in rows.items():
                        assert {k:row[k] for k in ('status','words','shape')}==rec['outcomes'][label]
                        if label in oracle:assert row['words']==oracle[label]
                    assert rows['normal']['storage']==rec['storage']
                    if roots and arm=='matched-work':
                        head=str(roots[0]['header'])
                        for lbl in ('normal','changed','impulse','retry'):
                            assert rows[lbl]['sites'][head][5:7]==[h*w,1]
                        assert rows['normal']['storage'][0]==2
                elif stream=='zero-capacity':assert all(r['status']==[103426,21] and not r['words'] for r in rows.values())
                elif stream=='partial-capacity':assert all(r['status']==[103426,33] and not r['words'] for r in rows.values())
                else:assert all(r['status']==[0,0] and r['storage']==rec['roomy_capacity_storage'] for r in rows.values())
    p='prior-bounded-failure/3x5-same/original/'
    d=parse(files[p+'partial-capacity.stdout'])
    assert all(t['status']==[103426,165] and not t['words'] for t in d.values())
    print(f'Verified {len(files)-1} archived files, 216 generic calls on 18 independently linked actors, 8 complete source-attribution calls, and the pre-fix one-slot failure. Native replay {args.replay}.')
if __name__=='__main__':run()
