"""Trace the reached row branches in each verified object with the input segment lengths."""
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
prior=read(Path('offset-pairs-profile/results.json'))
status=read(Path(s+'-probe-objects/results.json'))
assert len(status)==30 and all(k.startswith('spmv/')==v['changed'] for k,v in status.items())
def words(text):
    pattern=r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+'
    rows=re.findall(pattern,text)
    cut=max(i for i,(_,op) in enumerate([(i,x[0]) for i,x in decode(text).items()]) if op.startswith('ret'))
    return int(rows[0][0],16),[w for _,w in rows[:cut+1]]
def trace(asm,data,old):
    offsets=data['offsets']['values']
    counts=[b-a for a,b in zip(offsets,offsets[1:])]
    assert min(counts)>0
    n=len(counts)
    def span(x,y):return list(range(x,y+1,4))
    reached=[]
    paired=[]
    def target(pc,op,to):
        assert (asm[pc][0],int(asm[pc][1].split()[0],16))==(op,to),(pc,op,to,asm[pc])
    if old:
        for test in [(0x2c,'b.ls',0x50),(0x34,'b.lo',0x40),(0x4c,'b',0x98),(0x94,'b.eq',0xc0),(0xbc,'b.lo',0x98),(0xc8,'b.hs',0xd8),(0xd4,'b',0x18)]:target(*test)
        for i,width in enumerate(counts):
            reached+=span(0x18,0x2c)
            if width==1:
                reached+=span(0x30,0x34)+span(0x40,0x4c)+span(0x98,0xbc)
            else:
                reached+=span(0x50,0x94)+span(0x98,0xbc)*(width-2)
            reached+=span(0xc0,0xc8 if i+1==n else 0xd4)
    else:
        for test in [(0x24,'b.hs',0x48),(0x44,'b.ls',0x104),(0x58,'b.ls',0x7c),(0x60,'b.lo',0x6c),(0x78,'b',0xc4),
                     (0xc0,'b.eq',0xec),(0xe8,'b.lo',0xc4),(0xf4,'b.hs',0x204),(0x100,'b',0x1c),
                     (0x174,'b.lo',0x180),(0x17c,'b',0x1ac),(0x1a8,'b.lo',0x184),(0x1b8,'b.hs',0x1e4),
                     (0x1e0,'b.lo',0x1bc),(0x1f8,'b.hs',0x204),(0x200,'b',0x1c)]:target(*test)
        assert [asm[pos][0] for pos in span(0x160,0x16c)]==['uzp1.2d','fadd.2d','uzp2.2d','fadd.2d']
        assert [asm[pos][0] for pos in span(0x120,0x130)]==['cmp','ccmp','ccmp','ccmp','b.hs']
        i=0
        while i<n:
            width=counts[i]
            reached+=span(0x1c,0x24)
            if i+1<n:reached+=span(0x28,0x44)
            if i+1<n and min(width,counts[i+1])>=2:
                paired.append(i)
                reached+=span(0x104,0x174)
                if width==2: reached+=span(0x178,0x17c)
                else: reached+=[0x180]+span(0x184,0x1a8)*(width-2)
                reached+=span(0x1ac,0x1b8)+span(0x1bc,0x1e0)*(counts[i+1]-2)
                i+=2
                reached+=span(0x1e4,0x1f8 if i==n else 0x200)
            else:
                reached+=span(0x48,0x58)
                if width==1: reached+=span(0x5c,0x60)+span(0x6c,0x78)+span(0xc4,0xe8)
                else: reached+=span(0x7c,0xc0)+span(0xc4,0xe8)*(width-2)
                i+=1
                reached+=span(0xec,0xf4 if i==n else 0x100)
    ops=Counter(asm[pos][0] for pos in reached)
    assert not any('[sp' in asm[pc][1] for pc in reached)
    assert not any(op.startswith(('fmadd','fmla','fms')) for op in ops)
    assert ops['fmul']+2*ops['fmul.2d']==ops['fadd']+2*ops['fadd.2d']==sum(counts)
    assert ops['str']==n and ops['fadd.2d']==2*len(paired)
    assert ops['fmul.2d']==sum(w>=2 for w in counts)
    branches=sum(freq for op,freq in ops.items() if op=='b' or op.startswith('b.'))
    return dict(overall=dict(instructions=len(reached),branches=branches,opcodes=dict(ops)),paired=len(paired),singles=n-2*len(paired),
        pair_span=[0x50,0x94] if old else [0x104,0x200],all_terms=sum(counts))
def inspect(folder,area,role,key,counts):
    obj=folder/'entry.o'
    sha=digest(obj)
    meta=read(folder/'entry.metadata.json')
    [proof]=meta['ordered_gather_folds']
    assert proof['fixed_width']==None and proof['rows']==len(counts)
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
        root=Path(('offset-pairs' if old else s)+'-profile')/key
        assert words((root/'profile-leaf.asm').read_text())[1]==body
        if not old:
            assert diag[key]['sha256']==sha
            result['pair_samples']=[(d['pair'],d['n']) for d in diag[key]['samples'].values()]
    return result
out={}
for key,v in status.items():
    if not v['changed']:continue
    area=Path(s+'-proof',key)
    area.mkdir(parents=True,exist_ok=True)
    data=read(Path('cases',key,'typed-inputs.json'))
    offsets=data['offsets']['values']
    assert all(x<len(data['vector']['values']) for x in data['columns']['values'])
    assert offsets[0]==0 and offsets[-1]==len(data['columns']['values'])==len(data['weights']['values'])
    counts=[b-a for a,b in zip(offsets,offsets[1:])]
    r=[inspect(Path(x+'-qualified',key,'original'),area,role,key,counts) for x,role in [(p,'A'),(s,'B')]]
    print(key,Counter(counts),[(t['leaf_bytes'],t['overall']['instructions'],t['overall']['branches'],t['paired'],t['singles'],t.get('pair_samples')) for t in r],flush=True)
    if post:print('leaf placements',r[0]['placement']==r[1]['placement'])
    out[key]=dict(histogram=dict(Counter(counts)),before=r[0],after=r[1])
write(Path(s+'-proof/results.json'),out)
