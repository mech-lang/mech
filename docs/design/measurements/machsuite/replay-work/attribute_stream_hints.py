"""Trace the reached row branches in each verified object for fixed segmented gathers."""
from pathlib import Path
from collections import Counter
from attribute_window import decode
from profile_radix_hot_paths import OBJDUMP
from recover_workers import read,write,digest
import sys,subprocess,re
p,s=sys.argv[1:3]
post='--profile' in sys.argv
if post:
    plan=read(Path(s+'-matched/plan.json'))
    diag=read(Path(s+'-profile/results.json'))
prior=read(Path('padding-guards-profile/results.json'))
status=read(Path(s+'-probe-objects/results.json'))
assert len(status)==30 and all(k.startswith('ellpack/')==v['changed'] for k,v in status.items())
def words(text):
    pattern=r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+'
    rows=re.findall(pattern,text)
    cut=max(i for i,(_,op) in enumerate([(i,x[0]) for i,x in decode(text).items()]) if op.startswith('ret'))
    return int(rows[0][0],16),[w for _,w in rows[:cut+1]]
def trace(asm,data,old):
    from struct import pack
    from math import isfinite
    origin=next(pc for pc,(op,args) in asm.items() if op=='ldp' and '[x2]' in args)
    delta=origin-0x38
    def span(x,y):return list(range(x+delta,y+delta+1,4))
    def target(pc,op,to):
        pc+=delta;to+=delta
        assert (asm[pc][0],int(asm[pc][1].split(" <")[0].split()[-1],16))==(op,to),(pc,op,to,asm[pc])
    weights=data['weights']['values']
    keys=data['columns']['values']
    values=data['vector']['values']
    assert all(isfinite(f) for f in weights+values) and all(0<=k<len(values) for k in keys)
    total=len(weights)
    assert total==len(keys) and total%10==0
    n=total//10
    reached=[]
    pads=0
    loop=0x38 if old else 0x24
    if not old:
        assert [asm[pc][0] for pc in span(0x24,0x34)]==["add","cmp","b.hs","prfm","prfm"]
        target(0x2c,'b.hs',0x38)
        assert [asm[pc][1] for pc in span(0x30,0x34)]==['pldl1keep, [x1, #0x230]','pldl1keep, [x2, #0x230]']
        assert [asm[pc][1] for pc in span(0x190,0x194)]==['x1, x1, #0x50','x2, x2, #0x50']
        add=asm[0x24+delta][1].split(', ')
        assert add[1]=='x0'
        if add[2].startswith('#'):
            offset=int(add[2][1:],16)
        else:
            saved=[args.split(';')[0].strip() for pc,(op,args) in asm.items() if pc<0x24+delta and op=='mov' and args.startswith(add[2]+', #')]
            assert len(saved)==1
            offset=int(saved[0].split('#')[1],16)
        assert offset==(n-7)*8
        assert asm[0x28+delta][1].split(', ')==[asm[0x188+delta][1].split('[')[1][:-1],add[0]]
    for test in [(0x54,'b.hs',0x1b8),(0x98,'cbnz',0xd0),(0xcc,'b.vc',0x188),(0xec,'b.hs',0x1b8),
                 (0x114,'b.hs',0x1b8),(0x1a0,'b.eq',0x1ac),(0x1a8,'b',loop)]:target(*test)
    assert [asm[pc][0] for pc in span(0x6c,0x98)]==['ldp']*2+['ldr']*2+['orr.16b']*5+['umaxp.4s','mov.d','cbnz']
    assert [asm[pc][0] for pc in span(0xc4,0xcc)]==['fadd','fcmp','b.vc']
    assert len([pc for pc,(op,args) in asm.items() if op=='ldr' and '[x3]' in args and pc<origin])==1
    assert all(asm[pc][0]!='fmul' for pc in span(0x38,0x1a8))
    for i in range(n):
        start=i*10
        suffix=range(start+4,start+10)
        padded=all(keys[j]==0 and pack('d',weights[j])==bytes(8) for j in suffix)
        if padded:
            acc=0.
            for j in range(start,start+4):acc+=weights[j]*values[keys[j]]
            assert isfinite(acc)
            first=acc+0.*values[0]
            for j in suffix:acc+=weights[j]*values[keys[j]]
            assert pack('d',acc)==pack('d',first)
            pads+=1
        if not old:
            reached+=span(0x24,0x2c)
            if i*8<offset:
                assert i*80+560<(total*8)
                reached+=span(0x30,0x34)
        reached+=span(0x38,0x98)
        reached+=span(0x9c,0xcc) if padded else span(0xd0,0x184)
        reached+=span(0x188,0x1a0 if i+1==n else 0x1a8)
    hot=[loop,0x1a8]
    ops=Counter(asm[pc][0] for pc in reached)
    assert not any('[sp' in asm[pc][1] for pc in reached)
    assert not any(op.startswith(('fmadd','fmla','fms')) for op in ops)
    assert ops['fadd']+2*ops['fadd.2d']==total-5*pads
    assert ops['fmul']+2*ops['fmul.2d']==total-6*pads
    assert ops['str']==n
    dynamic_gathers=sum(1 for pc in reached if asm[pc][0]=='ldr' and '[x3,' in asm[pc][1])
    assert dynamic_gathers==total-6*pads,(dynamic_gathers,total,pads)
    branches=sum(freq for op,freq in ops.items() if op in ('b','cbnz','cbz','tbnz','tbz') or op.startswith('b.'))
    return dict(overall=dict(instructions=len(reached),branches=branches,opcodes=dict(ops)),padded=pads,rows=n,
        indirect_gathers=dynamic_gathers,body_range=[pc+delta for pc in hot],products=total-6*pads,zero_reads=1,prefetches=ops["prfm"])
def inspect(folder,area,role,key,counts):
    obj=folder/'entry.o'
    sha=digest(obj)
    meta=read(folder/'entry.metadata.json')
    [proof]=meta['ordered_gather_folds']
    assert proof['fixed_width']==10 and proof['rows']*10==counts
    assert sha==meta['object_sha256']==digest(folder.parent/'decoded/entry.o')
    def dump(exe,name):
        asm=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_.Lfn6',exe],text=True)
        (area/(role+'-'+name+'.asm')).write_text(asm)
        return asm
    raw=dump(obj,'object')
    asm=decode(raw)
    _,body=words(raw)
    old=role=='A'
    if old:assert prior[key]['sha256']==sha
    result=trace(asm,read(Path("cases",key,"typed-inputs.json")),old)
    result.update(sha=sha,leaf_bytes=len(body)*4)
    if post:
        result['placement']={}
        for lane in ['whole','entry']:
            actor=plan['actors'][lane][key][role]
            binary=Path(actor['path'])/actor['binary']
            assert digest(binary)==actor['binary_sha256'] and digest(binary.parent/'entry.o')==sha
            addr,live=words(dump(binary,lane))
            assert live==body
            result['placement'][lane]=addr
        root=Path(('padding-guards' if old else s)+'-profile')/key
        assert words((root/'profile-leaf.asm').read_text())[1]==body
        if not old:
            assert diag[key]['sha256']==sha
            result['body_samples']=[(d['body'],d['n']) for d in diag[key]['samples'].values()]
    return result
out={}
for key,v in status.items():
    if not v['changed']:continue
    area=Path(s+'-proof',key)
    area.mkdir(parents=True,exist_ok=True)
    data=read(Path('cases',key,'typed-inputs.json'))
    r=[inspect(Path(x+'-qualified',key,'original'),area,role,key,len(data['columns']['values'])) for x,role in [(p,'A'),(s,'B')]]
    print(key,[(t['leaf_bytes'],t['overall']['instructions'],t['overall']['branches'],t['indirect_gathers'],t['products'],t['padded'],t['rows']) for t in r],flush=True)
    assert r[0]['padded']==r[1]['padded']
    assert r[0]['prefetches']==0 and r[1]['prefetches']==2*(r[1]['rows']-7)
    assert r[0]['overall']['instructions']+5*r[1]['rows']-14==r[1]['overall']['instructions']
    assert r[0]['overall']['branches']+r[1]['rows']==r[1]['overall']['branches']
    print("stream hints",r[1]['prefetches'],"extra branches",r[1]['overall']['branches']-r[0]['overall']['branches'],flush=True)
    if post:print('leaf placements',r[0]['placement']==r[1]['placement'])
    out[key]=dict(before=r[0],after=r[1])
write(Path(s+'-proof/results.json'),out)
