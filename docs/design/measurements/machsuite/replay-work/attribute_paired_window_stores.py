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
    vector=[(l,h,c) for l,h,c in circuits if c['mla.4s'] and sum(c.values())<90]
    if vector:
        vec=vector[0] if key.startswith('stencil3d/') else max(vector,key=lambda z:z[2]['mla.4s'])
    else:
        vec=next((l,h,c) for l,h,c in circuits if c['mla.4s'])
    def loop_info(info):
        lo,hi,ops=info
        mem=Counter()
        for i in range(lo,hi+4,4):
            op,args=asm[i]
            if '[sp' in args: mem['sp']+=1
            if op in ('stur','str','stp') and args.startswith('q'):
                mem['pairs' if op=='stp' else 'singles']+=1
            if op in ('ldur','ldr','ldp') and args.startswith('q'):
                mem['vector_loads']+=2 if op=='ldp' else 1
        return dict(lo=lo,hi=hi,ops=dict(ops),size=sum(ops.values()),stack=mem['sp'],loads=mem['vector_loads'],singles=mem['singles'],pairs=mem['pairs'])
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
    for name in ['mul.4s','mla.4s','sshll.2d','sshll2.2d','add.4s']:
        assert a['main']['ops'].get(name)==b['main']['ops'].get(name)
    assert a['main']['loads']==b['main']['loads']
    assert a['scan']['loads']==b['scan']['loads']
    assert a['main']['singles']-b['main']['singles']==2*b['main']['pairs']>0 and a['main']['pairs']==0
    assert b['main']['singles']==int(key=='stencil3d/small')  # common edge-vector copy inside the row loop
    assert a['main']['size']>b['main']['size'],(key,a['main']['ops'],b['main']['ops'])
    print(key,'vector stores per main iteration',a['main']['singles'],'to',b['main']['pairs'],'pairs and',b['main']['singles'],'unchanged single')
    assert a['main']['stack']==b['main']['stack']==0
    for form in ('original','decoded'):
        r=read(Path(s+'-replay/results.json'))[key+'/'+form]
        assert r['before']==r['after'] and r['before'][3] in (1,2)
    print(key,[(v['leaf_bytes'],v['main']['size'],v['main']['loads'],v['main']['stack']) for v in [a,b]])
    if post:
        print('placements matched',a['addresses']==b['addresses'],'scan/leaf, main/leaf',[[[round(x['scan']/x['leaf'],3),round(x['main']/x['leaf'],3)] for x in r['samples']] for r in (a,b)],flush=True)
    return dict(before=a,after=b)
results={key:compare(key) for key in keys}
write(proof/'results.json',results)
