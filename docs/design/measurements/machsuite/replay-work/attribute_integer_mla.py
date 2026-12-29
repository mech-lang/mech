from attribute_window import loops,decode
from pathlib import Path
from recover_workers import read,digest,write
from profile_radix_hot_paths import OBJDUMP
import subprocess
cases=read(Path('integer-mla-probe-objects/results.json'))
keys=[k for k,r in cases.items() if r['changed']]
assert len(keys)==6 and all(k.startswith('stencil') for k in keys),keys
out=Path('integer-mla-census')
proof={}
for key in keys:
    a=Path('packed-magnitude-window-profile',key,'Lfn6-object.asm')
    f=Path('integer-mla-probe-objects',key,'entry.o')
    assert digest(f)==cases[key]['sha256']
    t=out/key
    t.mkdir(exist_ok=True,parents=True)
    raw=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_.Lfn6',f],text=True)
    (t/'mla-leaf.asm').write_text(raw)
    (t/'prior-leaf.asm').write_text(a.read_text())
    rows={}
    for label,asm in [('before',decode(a.read_text())),('after',decode(raw))]:
        start,end,counts=next((start,end,c) for start,end,c in loops(asm) if c['mul.4s']+c['mla.4s'])
        rows[label]=dict(start=start,end=end,instructions=sum(counts.values()),ops=counts)
    before,after=[x['ops'] for x in rows.values()]
    assert before['mla.4s']==0 and after['mla.4s']>0
    assert all(before[op]-after[op]==after['mla.4s'] for op in ['mul.4s','add.4s'])
    assert sum(before.values())-sum(after.values())==after['mla.4s']
    print(key,rows['before']['instructions'],'->',rows['after']['instructions'],after['mla.4s'],'MLA',flush=True)
    proof[key]=rows
write(out/'results.json',proof)
