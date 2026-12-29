from attribute_window import loops,decode
from pathlib import Path
from recover_workers import read,digest,write
from profile_radix_hot_paths import OBJDUMP
import subprocess
cases=read(Path('packed-magnitude-probe-objects/results.json'))
keys=[k for k,r in cases.items() if r['changed']]
assert len(keys)==6 and all(k.startswith('stencil') for k in keys),keys
out=Path('packed-magnitude-census')
proof={}
for key in keys:
    a=Path('ordinal-gather-window-profile',key,'Lfn6-object.asm')
    f=Path('packed-magnitude-probe-objects',key,'entry.o')
    assert digest(f)==cases[key]['sha256']
    t=out/key
    t.mkdir(exist_ok=True,parents=True)
    raw=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_.Lfn6',f],text=True)
    (t/'packed-leaf.asm').write_text(raw)
    lo,hi=decode(a.read_text()),decode(raw)
    rows={}
    for label,asm,op,terms in [('before',lo,'sqxtn.2s',1),('after',hi,'abs.4s',4)]:
        start,end,counts=next((start,end,c) for start,end,c in loops(asm) if c[op]==terms)
        assert counts['sqxtn.2s']==terms and counts['sqxtn2.4s']==terms
        rows[label]=dict(start=start,end=end,instructions=sum(counts.values()),ops=counts,words=terms*4)
    assert rows['after']['instructions'] < 4*rows['before']['instructions']
    print(key,rows['before']['instructions']*4,'->',rows['after']['instructions'],rows['after']['ops'],flush=True)
    proof[key]=rows
write(out/'results.json',proof)
