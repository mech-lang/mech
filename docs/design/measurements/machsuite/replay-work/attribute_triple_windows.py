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
    vector=[(l,h,c) for l,h,c in circuits if c['mla.4s'] and c['b.lo']==1]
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
            if op in ('ldur','ldr','ldp') and args.startswith('q'):
                mem['vector_loads']+=2 if op=='ldp' else 1
        return dict(lo=lo,hi=hi,ops=dict(ops),size=sum(ops.values()),stack=mem['sp'],loads=mem['vector_loads'])
    record=dict(leaf_bytes=4*len(body),sha=sha,scan=loop_info(scan),vectors=[loop_info(v) for v in vector],main=loop_info(vec))
    if post:
        root=Path(('band-storage' if stem==p else stem)+'-window-profile')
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
    for result,counts in [(a,(2,16,0)),(b,(3,24,0))]:
        info=result['main']
        ops=info['ops']
        assert tuple(ops.get(op,0) for op in ('mul.4s','mla.4s','add.4s'))==counts,info
        assert info['loads']==(12 if result is a else 15) and not info['stack'],info
        assert ops.get('sshll.2d')==ops.get('sshll2.2d')==counts[0]
    assert a['scan']['ops']==b['scan']['ops']
    assert b['main']['size']*2 < a['main']['size']*3
    for form in ('original','decoded'):
        r=read(Path(s+'-replay/results.json'))[key+'/'+form]
        assert r['before']==r['after']
    # Distinguish a local bank by its explicit stack frame, a separate
    # heap bank by the second request, and a bank in the result by its
    # initial address calculation from the output argument.
    source=Path('cases',key,'main.mec').read_text()
    rows,columns=map(int,re.search(r'row < (\d+)u64 && col < (\d+)u64',source).groups())
    groups=(columns+3)//4
    packed=read(Path(s+'-replay/results.json'))[key+'/original']['after'][2]==1
    assembly=decode((proof/key/'B-object.asm').read_text())
    local=any(op=='sub' and args.startswith('sp, sp,') for op,args in assembly.values())
    packed=packed and not local
    if packed: assert any(op=='add' and ', x0, #' in args for pc,(op,args) in assembly.items() if pc<0x28)
    for record,depth in [(a,2),(b,3)]:
        full=(rows-int(packed and depth==3))//depth
        tail=rows-depth*full
        singles=[m for m in record['vectors'] if m['ops']['mla.4s']==8 and m['loads']==9]
        assert not tail or singles, (key,depth,tail,record['vectors'])
        record['work']=dict(batch_rows=depth,full=full,singles=tail,groups_per_row=groups,
                    vector_loads=(full*record['main']['loads']+tail*9)*groups,vector_multiplies=9*rows*groups)
    print('Interior including tails',a['work'],b['work'])
    print(key,[(v['leaf_bytes'],v['main']['size'],v['main']['loads'],v['main']['stack']) for v in [a,b]])
    if post:
        print('placements matched',a['addresses']==b['addresses'],'scan/leaf, main/leaf',[[[round(x['scan']/x['leaf'],3),round(x['main']/x['leaf'],3)] for x in r['samples']] for r in (a,b)],flush=True)
    return dict(before=a,after=b)
results={key:compare(key) for key in keys}
write(proof/'results.json',results)
