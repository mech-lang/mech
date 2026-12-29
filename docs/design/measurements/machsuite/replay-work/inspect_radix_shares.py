from pathlib import Path
from attribute_window import decode,loops
from collections import Counter
import sys
p=Path(sys.argv[1]+'-radix-profile')
for size in ['small','stock','large']:
    for lang,binary in [('mech','mech-entry'),('clang','c-profile')]:
        t=(p/size/(binary+'.asm')).read_text()
        m=decode(t)
        counts=[]
        for period in [173,277]:
            c=Counter()
            for line in (p/size/f'{lang}-{period}.samples').read_text().splitlines():
                stage,n,i,_,symbol=line.split(' ',4)
                if stage=='1':c[int(i)]+=int(n)
            counts.append(c)
        print(size,lang)
        for l,h,ops in loops(m):
            if (h-l)>420:continue
            shares=[round(100*sum(c[i] for i in range(l,h+4,4))/sum(c.values()),1) for c in counts]
            if max(shares)<2:continue
            print(hex(l),hex(h),sum(ops.values()),shares,*(f'{op}:{ops[op]}' for op in ['ldr','str','ldp','stp','lsr','add','and','ubfx','b.lo','b.ne'] if ops[op]))
