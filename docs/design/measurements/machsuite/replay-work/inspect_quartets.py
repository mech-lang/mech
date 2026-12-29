import subprocess,sys,re
from profile_radix_hot_paths import OBJDUMP
from pathlib import Path
from attribute_window import decode
from collections import Counter
def backwards(start,code):
    for pc,(op,args) in code.items():
        if op not in ('b','cbnz','cbz','tbnz','tbz') and not op.startswith('b.'):continue
        m=re.search(r'(0x[0-9a-f]+)\s*$',args.split(' <')[0])
        if not m:continue
        lo=int(m[1],16)-start
        if not lo in code or lo>=pc or pc-lo>=360:continue
        hist=Counter(code[o][0] for o in range(lo,pc+4,4))
        if sum(n for k,n in hist.items() if k.startswith('fmul'))>=4:yield lo,pc,hist
def main():
    for f in sys.argv[1:]:
        text=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',f],text=True)
        base=int(re.search(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+[0-9a-f]{8}[ \t]+',text)[1],16)
        code=decode(text)
        print(f,hex(base))
        for lo,hi,h in backwards(base,code):
            print(hex(lo),hex(hi),sum(h.values()),' '.join(f'{k}:{v}' for k,v in h.items() if k.startswith(('f','zip','b','cb','ld','trn'))))
if __name__=='__main__':main()
