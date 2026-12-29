from pathlib import Path
import json,re
from collections import Counter
def decode(text):
    m=re.findall(r'(?m)^[ \t]*([a-f0-9]+):[ \t]+[a-f0-9]{8}[ \t]+(\S+)[ \t]*(.*)$',text)
    base=int(m[0][0],16)
    return {int(p,16)-base:(op,args) for p,op,args in m}
def loops(asm):
    out=[]
    for pc,(op,what) in asm.items():
        if (op not in ('b','cbnz','cbz','tbnz','tbz') and not op.startswith('b.')) or '0x' not in what:continue
        off=re.search(r'\+0x([0-9a-f]+)>',what)
        if not off:continue
        lo=int(off[1],16)
        if lo>=pc:continue
        work=Counter(asm[i][0] for i in range(lo,pc+4,4))
        out.append((lo,pc,work))
    return sorted(out,key=lambda t:t[1]-t[0])
def classify(path):
    p=Path(path)
    for case,v in json.load(open(p/'results.json')).items():
        rows=[r for k,r in v['results'].items() if 'mech' in k]
        pcs=Counter()
        for r in rows:pcs.update({int(i):n for i,n in r['leaf_samples'].items()})
        asm=decode((p/case/(v['meta']['symbol'][1:]+'-profile.asm')).read_text())
        c=decode((p/case/'c-profile.asm').read_text())
        print(case, sum(pcs.values()),'leaf samples')
        for lo,hi,work in loops(asm):
            if hi-lo>=460:continue
            share=sum(pcs[x] for x in range(lo,hi+1,4))/sum(pcs.values())
            print(' ',hex(lo),hex(hi),sum(work.values()),f'{share:.1%}',','.join(f'{k}:{j}' for k,j in work.items() if k in ('add','add.4s','mul.4s','ldr','cmhi.2d')))
        if case.endswith('stock'):
            for lo,hi,work in loops(c):
                if hi-lo<500:print(' C',hex(lo),hex(hi),sum(work.values()),dict(work))
if __name__=='__main__':
    import sys
    classify(sys.argv[1])
