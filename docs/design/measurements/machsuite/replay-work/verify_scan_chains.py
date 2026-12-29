"""Verify loop-carried unsigned maximum dependencies in reached packed scans."""
from pathlib import Path
from collections import Counter
from profile_radix_hot_paths import OBJDUMP
from attribute_window import decode,loops
from recover_workers import read,write,digest
import subprocess,sys,re

def scan(obj):
    asm=decode(subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_.Lfn6',obj],text=True))
    lo,hi,ops=next((lo,hi,cs) for lo,hi,cs in loops(asm) if cs['sqxtn.2s']>=4)
    registers={}
    carries=set()
    maxima=[]
    depth=0
    for pc in range(lo,hi+4,4):
        op,args=asm[pc]
        assert '[sp' not in args
        regs=re.findall(r'[vq](\d+)',args)
        if op=='umax.4s':
            dest,x,y=regs
            for r in (x,y):
                if r not in registers:
                    carries.add(r)
                    registers[r]=0
            d=max(registers[x],registers[y])+1
            registers[dest]=d
            depth=max(depth,d)
            maxima.append([dest,x,y])
        elif op=='mov.16b':
            registers[regs[0]]=registers[regs[1]]
        elif op=='abs.4s':
            registers[regs[0]]=0
    assert len(maxima)==4
    assert all(registers[r]>0 for r in carries)
    finish=0
    for pc in range(hi+4,max(asm),4):
        op,args=asm[pc]
        if op=='umax.4s':finish+=1
        if op=='cmhi.4s':break
    assert ops['ldp']==4 and ops['stp']==2 and all(ops[op]==4 for op in ('abs.4s','sqxtn.2s','sqxtn2.4s'))
    return dict(depth=depth,carry_count=len(carries),instructions=sum(ops.values()),maxima=maxima,finish=finish,object_sha=digest(obj))

prev,stem=sys.argv[1:3]
cases=read(Path(stem+'-probe-objects/results.json'))
records={}
for name,item in cases.items():
    assert bool(item['changed'])==name.startswith('stencil')
    if not item['changed']:continue
    a=scan(Path(prev+'-qualified',name,'original/entry.o'))
    b=scan(Path(stem+'-probe-objects',name,'entry.o'))
    assert (a['carry_count'],a['depth'],a['finish'])==(1,4,0),a
    assert (b['carry_count'],b['depth'],b['finish'])==(4,1,3),b
    print(name,'carry chains 1→4, depth 4→1, instructions',a['instructions'],b['instructions'],flush=True)
    records[name]=dict(before=a,after=b)
assert len(records)==6
write(Path(stem+'-scan-chains.json'),records)
