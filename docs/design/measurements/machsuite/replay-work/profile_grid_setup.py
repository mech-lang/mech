from pathlib import Path
from recover_workers import read,digest
from attribute_window import decode
from itertools import product
from collections import Counter
import re
def census(size):
    data=read(Path('cases/md-grid',size,'typed-fixture.json'))['inputs']
    counts=data['counts']['values']
    width=round(len(counts)**(1/3))
    xyz=list(zip(*(data[k]['values'] for k in ('xs','ys','zs')),strict=True))
    stride=len(xyz)//len(counts)
    assert len(xyz)==stride*len(counts) and width**3==len(counts) and max(counts)<=stride
    grid={loc:range(n*stride,n*stride+count) for n,(loc,count) in enumerate(zip(product(range(width),repeat=3),counts,strict=True))}
    miss=spans=members=packed=short=tails=unresolved=skips=nonempty=0
    for loc,points in grid.items():
        blocks=list(product(*(range(max(x-1,0),min(x+2,width)) for x in loc)))
        for point in points:
            for b in blocks:
                span=grid[b]
                spans+=1
                nonempty+=int(len(span)>0)
                members+=len(span)
                skips+=sum(xyz[q]==xyz[point] for q in span)
                if len(span)<2:short+=len(span)
                k=0
                while k+1<len(span):
                    if any(xyz[q][0]==xyz[point][0] for q in span[k:k+2]):
                        miss+=1
                        unresolved+=len(span)-k
                        break
                    packed+=1
                    k+=2
                else:
                    if len(span)>=2:tails+=len(span)-k
    assert members==2*packed+unresolved+short+tails and skips==sum(counts)
    return dict(points=sum(counts),spans=spans,nonempty=nonempty,guard_misses=miss,members=members,skips=skips,active=members-skips,pairs=packed,short=short,tails=tails,unresolved=unresolved,packed_fraction=2*packed/(members-skips))

from profile_radix_hot_paths import OBJDUMP
from recover_workers import write
import sys,subprocess
def raw(text):
    return re.findall(r'(?m)^[ \t]*[0-9a-f]+:[ \t]+([0-9a-f]{8})[ \t]+',text)
def disassemble(binary,name):
    return subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_'+name,binary],text=True)
out=Path(sys.argv[1]+'-grid-setup')
out.mkdir(exist_ok=True)
summary={}
for size in ['small','stock','large']:
    d=Path('rotated-offsets-md-profile',size)
    obj=Path(sys.argv[1]+'-qualified/md-grid',size,'original/entry.o')
    reference=Path('cases/md-grid',size,'c-worker')
    assert digest(obj)==digest(d/'entry.o')==read(obj.parent/'entry.metadata.json')['object_sha256']
    c=disassemble(reference,'md')
    (out/(size+'-clang.asm')).write_text(c)
    cc=decode(c)
    cp=decode((d/'c-profile.asm').read_text())
    immediate=[a for a,(op,arg) in cc.items() if op=='fmov' and '#' in arg]
    firstdiv=min(a for a,(op,arg) in cc.items() if op.startswith('fdiv'))
    assert len(immediate)>=3 and immediate[2]<firstdiv
    early=[(a,cc[a]) for a in immediate if a<firstdiv]
    m=disassemble(obj,'mech_compact_closed_v2')
    (out/(size+'-mech.asm')).write_text(m)
    code=decode(m)
    hi=next(a for a,(op,args) in code.items() if op=='fdiv.2d')
    lo=next(i for i in range(hi-204,hi-40,4) if code[i][0]=='ldr' and code[i][1].startswith('d'))
    end=hi-68
    region=range(lo,end,4)
    hist=Counter(code[i][0] for i in region)
    assert hist==Counter(**{'dup.2d':6,'ldr':3,'mov':3,'fmov':3,'sub':1,'cmp':1,'b.hs':1})
    assert raw(m)[lo//4:end//4]==raw((d/'mech-entry.asm').read_text())[lo//4:end//4]
    constants=[code[i][1].split(';')[0].split('#')[1].strip() for i in region if code[i][0]=='mov']
    assert constants==['0x3ff0000000000000','0x3ff8000000000000','0x4000000000000000']
    hit=[]
    for p in [173,277]:
        hits=Counter()
        for l in (d/f'samples-{p}.txt').read_text().splitlines():
            if l.startswith("1 "):
                _,n,pc,*_=l.split()
                hits[int(pc)]+=int(n)
        hit.append([sum(hits[i] for i in region),sum(hits.values())])
    walk=census(size)
    now=9*walk['nonempty']
    proposed=9*walk['points']
    print(size,'prepared constants',now,'instructions, once per origin',proposed,'delta',now-proposed,'whole setup sample shares',[round(100*n/t,2) for n,t in hit],early)
    summary[size]=dict(parent=digest(obj),clang=digest(reference),c_early_immediates=early,mech_setup=[lo,end],setup=hist,mech_samples=hit,walk=walk,literal_groups=constants,literal_instructions=now,projected_if_hoisted=proposed)
write(out/'results.json',summary)
