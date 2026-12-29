from attribute_window import loops,decode
from pathlib import Path
from recover_workers import read,digest,write
from profile_radix_hot_paths import OBJDUMP
import subprocess
cases=read(Path('window-origin-probe-objects/results.json'))
keys=[k for k,r in cases.items() if r['changed']]
assert len(keys)==6 and all(k.startswith('stencil') for k in keys),keys
out=Path('window-origin-census')
proof={}
for key in keys:
    a=Path('integer-mla-window-profile',key,'Lfn6-object.asm')
    f=Path('window-origin-probe-objects',key,'entry.o')
    assert digest(f)==cases[key]['sha256']
    t=out/key
    t.mkdir(exist_ok=True,parents=True)
    raw=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_.Lfn6',f],text=True)
    (t/'origin-leaf.asm').write_text(raw)
    (t/'prior-leaf.asm').write_text(a.read_text())
    rows={}
    for label,asm in [('before',decode(a.read_text())),('after',decode(raw))]:
        start,end,counts=next((start,end,c) for start,end,c in loops(asm) if c['mul.4s']+c['mla.4s'])
        rows[label]=dict(start=start,end=end,instructions=sum(counts.values()),ops=counts)
    before,after=[x['ops'] for x in rows.values()]
    for op in ('mla.4s','add.4s','mul.4s','sshll.2d','sshll2.2d','madd','mul'):
        assert before[op]==after[op],(key,op,before[op],after[op])
    def memory(ins):
        return sum(ins[op] for op in ('ldr','ldur','str','stur'))
    def addressing(ins):
        return sum(ins[op] for op in ('mov','add','sub','lsl'))
    print(key,rows['before']['instructions'],'->',rows['after']['instructions'],'addressing',addressing(before),'->',addressing(after),'memory',memory(before),'->',memory(after),flush=True)
    proof[key]=rows
write(out/'results.json',proof)
