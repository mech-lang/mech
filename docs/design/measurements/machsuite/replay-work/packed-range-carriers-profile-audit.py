"""Verify the sampled roots and classify PCs from the exact continuing pair loop."""
from pathlib import Path
import re
import sys

from recover_workers import digest,read,write

s=sys.argv[1]
proof=read(Path(s+'-proof/results.json'))
out={}
for size in ('small','stock','large'):
    case='md-grid/'+size
    paired=proof[case]
    for role, side, folder in [
        ('A','before',Path('scaled-axes-md-profile',size)),
        ('B','after',Path(s+'-md-profile',size)),
    ]:
        row=paired[side]
        assert digest(folder/'entry.o')==row['object_sha256']
        pcs=set(row['offsets'])
        object=Path(s+'-proof',case,role+'-object.asm')
        linked=folder/'mech-entry.asm'
        def body(path):
            return re.findall(r'(?m)^[ \t]*[0-9a-f]+:[ \t]+([0-9a-f]{8})[ \t]+',path.read_text())
        a,b=body(object),body(linked)
        assert {p:a[p//4] for p in pcs}=={p:b[p//4] for p in pcs}
        results=[]
        for period in (173,277):
            samples=[]
            for line in (folder/f'samples-{period}.txt').read_text().splitlines():
                if line.startswith('1 '):
                    _,count,offset,*_ = line.split()
                    samples.append((int(offset),int(count)))
            total=sum(n for _,n in samples)
            reached=sum(n for p,n in samples if p in pcs)
            assert 0<reached<total
            results.append(dict(samples=total,paired=reached,fraction=reached/total))
        out[f'{size}/{role}']=results
        print(size,role,*[f"{x['fraction']:.1%}" for x in results],flush=True)
write(Path(s+'-profile-audit.json'),out)
