"""Identify compact cell windows in the actual generated body."""
from inspect_quartets import *
def branch(args,base):
    m=re.search(r'(0x[0-9a-f]+)\s*$',args.split(' <')[0])
    return int(m[1],16)-base if m else None
def windows(base,code):
    for pc,(ins,args) in code.items():
        if ins!='b' and not ins.startswith('b.'):continue
        lo=branch(args,base)
        if lo is None or lo not in code or pc-lo>768 or lo>=pc:continue
        if ins=='b':
            at=next((q for q in range(lo,min(lo+28,pc),4) if code[q][0]=='b.lo'),None)
            if at is None:continue
            tile=branch(code[at][1],base)
            if tile is None or not at<tile<=pc:continue
            on=list(range(lo,at+4,4))+list(range(tile,pc+4,4))
        else:on=list(range(lo,pc+4,4))
        h=Counter(code[x][0] for x in on)
        if h['fmul.2d']>=4 and h['fsub.2d']>=2 and h['cmeq.2d']>=2:
            yield lo,pc,on,h
def main():
    for f in sys.argv[1:]:
        text=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',f],text=True)
        base=int(re.search(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+[0-9a-f]{8}[ \t]+',text)[1],16)
        code=decode(text)
        print(f,hex(base))
        for lo,hi,on,h in windows(base,code):
            print(hex(lo),hex(hi),len(on),dict(h),'stack',sum('[sp' in code[x][1] for x in on))
if __name__=='__main__':main()
