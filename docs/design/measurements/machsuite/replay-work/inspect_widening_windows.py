"""Record the generated SIMD operations before timing any compiler source change."""
from profile_radix_hot_paths import OBJDUMP
from attribute_window import loops,decode
from recover_workers import read,write,digest
from pathlib import Path
import subprocess,sys
stem=sys.argv[1]
root=Path(stem+'-probe-objects')
plans=read(root/'results.json')
assert len(plans)==30
out={}
for key,row in plans.items():
 if not row['changed']: continue
 obj=root/key/'entry.o'
 assert digest(obj)==row['sha256']
 asm=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_.Lfn6',obj],text=True,stderr=subprocess.PIPE)
 assert '_.Lfn6' in asm,key
 (root/key/'window.asm').write_text(asm)
 code=decode(asm)
 bodies=[]
 for lo,hi,ops in loops(code):
    if not (ops['mla.4s']+ops['smlal.4s']):continue
    bodies.append(dict(lo=lo,hi=hi,inst=sum(ops.values()),stack=sum('[sp' in code[i][1] for i in range(lo,hi+4,4)),ops=dict(ops)))
 out[key]=dict(sha=row['sha256'],loops=bodies)
 print(key,[(q['inst'],q['stack'],{k:v for k,v in q['ops'].items() if v and ('mla' in k or 'mull' in k or 'sshll.4s' in k or 'sshll2.4s' in k)}) for q in bodies if q['ops'].get('b.lo',0)==1])
write(root/'preflight.json',out)
