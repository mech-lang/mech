"""Attribute the exact paired body in the object, matched measurement and profile."""
from pathlib import Path
from collections import Counter
from recover_workers import read,write,digest
from profile_radix_hot_paths import OBJDUMP
from attribute_window import decode,loops
import re,subprocess,sys

def body(text,op,groups=1):
    asm=decode(text)
    choices=sorted((hi-lo,lo,hi,ops) for lo,hi,ops in loops(asm) if ops[op]==groups)
    _,lo,hi,ops=choices[0]
    bits=re.findall(r'(?m)^[ \t]*[a-f0-9]+:[ \t]+([a-f0-9]{8})[ \t]+',text)
    assert len(bits)==len(asm)
    cold=[]
    if op=='fdiv.2d':
        for pc in range(lo,hi,4):
            inst,arg=asm[pc]
            if inst=='b.lo':
                dest=int(re.search(r'\+0x([0-9a-f]+)>',arg)[1],16)
                if pc<dest<=hi:
                    # Guard success jumps over the spill and ordinary retry.
                    assert asm[dest-4][0]=='b' and int(re.search(r'\+0x([0-9a-f]+)>',asm[dest-4][1])[1],16)>hi
                    cold.extend(range(pc+4,dest,4))
        ops=Counter(asm[i][0] for i in range(lo,hi+1,4) if i not in cold)
    return dict(cold=cold,branches=sum(n for op,n in ops.items() if op.startswith(('b.','cb','tb')) or op=='b'),instructions=sum(ops.values()),bounds=[lo,hi],stack=sum('[sp' in asm[i][1] for i in range(lo,hi+1,4) if i not in cold),ops=dict(ops),words=bits[lo//4:hi//4+1])
for name in ['packed-sums-knn-profile','projection-moves-knn-profile']:
 for m in ['small','stock','large']:
    d=Path(name,m)
    a=decode((d/'mech-entry.asm').read_text())
    leaf=read(Path(name,'results.json'))[m]
    bodyinfo=body((d/'mech-entry.asm').read_text(),'fdiv.2d',2)
    lo,hi=bodyinfo['bounds']
    excluded=set(bodyinfo['cold'])
    print(bodyinfo['instructions'],bodyinfo['branches'],bodyinfo['stack'],len(excluded))
    r=Counter()
    for hz in [173,277]:
        for line in (d/f'samples-{hz}.txt').read_text().splitlines():
            if line.startswith('1 '):
                _,count,pc,_,symbol=line.split(' ',4)
                r[int(pc)]+=int(count)
    total=sum(r.values())
    inside=sum(n for pc,n in r.items() if lo<=pc<=hi and pc not in excluded)
    root=sum(n for pc,n in r.items() if pc in a)
    rest=Counter({pc:n for pc,n in r.items() if pc in a and not lo<=pc<=hi})
    print(name,m,lo,hi,total,*[round(x/total*100,1) for x in (inside,root-inside,total-root)])
    print(' '.join(f'{lo:x}..{lo+127:x} {sum(n for pc,n in rest.items() if lo<=pc<lo+128)*100/total:.1f}%' for lo in sorted({pc//128*128 for pc in rest}) if sum(n for pc,n in rest.items() if lo<=pc<lo+128)/total>.02))
