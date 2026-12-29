"""Check exact timed leaves, diagnostic captures and two implementation-specific loop bodies."""
from attribute_window import loops,decode
from pathlib import Path
from collections import Counter
from recover_workers import read,digest,write
from profile_radix_hot_paths import OBJDUMP
import re,subprocess,sys
p,s=sys.argv[1:3]
post='--profile' in sys.argv
plan=read(Path(s+'-matched/plan.json')) if post else None
keys=[k for k,v in read(Path(s+'-probe-objects/results.json')).items() if v['changed']]
assert keys and all(k.startswith('stencil') for k in keys)
proof=Path(s+'-proof')
def words(text):
    rows=re.findall(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+',text)
    last=max(i for i,(op,args) in decode(text).items() if op.startswith('ret'))//4+1
    return int(rows[0][0],16),[w for i,w in rows[:last]]
def inspect(stem,key,role):
    source=Path(stem+'-qualified',key,'original')
    obj=source/'entry.o'
    out=proof/key
    out.mkdir(parents=True,exist_ok=True)
    sha=digest(obj)
    assert sha==read(source/'entry.metadata.json')['object_sha256']==digest(source.parent/'decoded/entry.o')
    def dump(binary,label):
        text=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_.Lfn6',binary],text=True,stderr=subprocess.PIPE)
        (out/(role+'-'+label+'.asm')).write_text(text)
        return text
    t=dump(obj,'object')
    _,body=words(t)
    asm=decode(t)
    circuits=loops(asm)
    scan=next((l,h,c) for l,h,c in circuits if c['sqxtn.2s']>=4)
    vector=[(l,h,c) for l,h,c in circuits if (c['mla.4s'] or c['smlal.4s']) and c['b.lo']==1]
    if vector:
        vec=vector[0] if key.startswith('stencil3d/') else max(vector,key=lambda z:z[2]['mla.4s']+z[2]['smlal.4s'])
    else:
        vec=next((l,h,c) for l,h,c in circuits if c['mla.4s'])
    def loop_info(info):
        lo,hi,ops=info
        mem=Counter()
        for i in range(lo,hi+4,4):
            op,args=asm[i]
            if '[sp' in args: mem['sp']+=1
            if op in ('ldur','ldr','ldp') and args.startswith('q'):
                mem['vector_loads']+=2 if op=='ldp' else 1
        return dict(lo=lo,hi=hi,ops=dict(ops),size=sum(ops.values()),stack=mem['sp'],loads=mem['vector_loads'])
    record=dict(leaf_bytes=4*len(body),sha=sha,scan=loop_info(scan),vectors=[loop_info(v) for v in vector],main=loop_info(vec))
    if post:
        root=Path(stem+'-window-profile')
        stats=read(root/'results.json')[key]
        assert stats['meta']['sha']==sha
        assert words((root/key/'Lfn6-profile.asm').read_text())[1]==body
        recorded={}
        for lane in ['entry','whole']:
            actor=plan['actors'][lane][key][role]
            exe=Path(actor['path'])/actor['binary']
            assert digest(exe)==actor['binary_sha256'] and digest(exe.parent/'entry.o')==sha
            addr,linked=words(dump(exe,lane))
            assert linked==body
            recorded[lane]=addr
        record['addresses']=recorded
        samples=[]
        for k,v in stats['results'].items():
            if not k.startswith('mech-'):continue
            counts=Counter({int(pc):n for pc,n in v['leaf_samples'].items()})
            def count(info):return sum(counts[i] for i in range(info['lo'],1+info['hi'],4))
            samples.append(dict(total=sum(v['symbols'].values()),leaf=sum(counts.values()),scan=count(record['scan']),main=count(record['main'])))
        assert len(samples)==2 and all(row['scan'] and row['main'] for row in samples)
        record['samples']=samples
    return record

def compare(key):
    a,b=inspect(p,key,'A'),inspect(s,key,'B')
    assert a['sha']!=b['sha']
    assert key.startswith('stencil2d/')
    source=Path('cases',key,'main.mec').read_text()
    rows,columns=map(int,re.search(r'row < (\d+)u64 && col < (\d+)u64',source).groups())
    n=read(Path('fixtures.json'))['fixtures'][key]['input_shapes']['source-grid'][1]
    for form in ('original','decoded'):
        r=read(Path(s+'-replay/results.json'))[key+'/'+form]
        assert r['before']==r['after'] and r['after'][2]==1
    for record,role,lanes in [(a,'A',8),(b,'B',8)]:
        info=record['main']
        ops=Counter(info['ops'])
        assert info['loads']==15 and not info['stack'],info
        if lanes==4:
            assert (ops['mul.4s'],ops['mla.4s'])==(3,24)
        else:
            assert tuple(ops[k] for k in ('smull.4s','smull2.4s','smlal.4s','smlal2.4s'))==(3,3,24,24),info
            assert not any(ops[k] for k in ('mla.4s','sshll.4s','sshll2.4s')),info
        assert ops['sshll.2d']==ops['sshll2.2d']==3*lanes//4
        assert record['scan']['ops']['sqxtn.2s']==lanes
        assembly=decode((proof/key/(role+'-object.asm')).read_text())
        local=any(op=='sub' and args.startswith('sp, sp,') for op,args in assembly.values())
        output=any(op=='add' and ', x0, ' in args for pc,(op,args) in assembly.items() if pc<0x28)
        heap=r['before' if role=='A' else 'after'][2]==2
        assert sum([heap,local,output])==1,(role,key,heap,local,output)
        groups=(columns+lanes-1)//lanes
        full=(rows-int(output))//3
        tail=rows-3*full
        singles=[m for m in record['vectors'] if (m['ops'].get('mla.4s',0)+m['ops'].get('smlal.4s',0))==8 and m['loads']==9]
        assert not tail or singles, (key,role,tail,record['vectors'])
        record['work']=dict(storage=('output' if output else 'stack' if local else 'heap'),
            written_bank_bytes=n*(16//lanes),scan_inst_per_32=record['scan']['size']*8//lanes,inst_per_24=info['size']*8//lanes,
            batch_rows=3,full=full,singles=tail,groups_per_row=groups,
            vector_loads=(full*info['loads']+tail*9)*groups,vector_multiplies=9*rows*groups*(lanes//4))
    eligible=True
    assert (b['work']['inst_per_24'] < a['work']['inst_per_24']) == eligible
    assert b['work']['inst_per_24'] <= a['work']['inst_per_24']
    assert b['work']['vector_loads']==a['work']['vector_loads']
    assert all(a['work'][k]==b['work'][k] for k in a['work'] if k!='inst_per_24')
    for record in (a,b):
        body=record['main']
        ops=Counter(body['ops'])
        body['address_ops']=sum(ops[x] for x in ['add','lsl','sub','mov'])
        assert ops['str']+ops['stur']+2*ops['stp']==12,(key,ops)
        [tail]=[r for r in record['vectors'] if r['ops'].get('smlal.4s')==8 and r['loads']==9]
        record['single']=tail
        assert tail['stack']==0 and tail['ops']['str']==4
    assert (a['main']['address_ops']>b['main']['address_ops'])==eligible
    assert a['single']['size']-b['single']['size']==4
    b['removed_body_operations']=((a['main']['size']-b['main']['size'])*a['work']['full']+(a['single']['size']-b['single']['size'])*a['work']['singles'])*(columns//8)
    print('address operations per main loop',a['main']['address_ops'],b['main']['address_ops'],'saved across full vectors excluding overlapped tails',b['removed_body_operations'])
    print('Interior including tails',a['work'],b['work'])
    print(key,[(v['leaf_bytes'],v['main']['size'],v['main']['loads'],v['main']['stack']) for v in [a,b]])
    if post:
        print('placements matched',a['addresses']==b['addresses'],'scan/leaf, main/leaf',[[[round(x['scan']/x['leaf'],3),round(x['main']/x['leaf'],3)] for x in r['samples']] for r in (a,b)],flush=True)
    return dict(before=a,after=b)
results={key:compare(key) for key in keys}
write(proof/'results.json',results)
