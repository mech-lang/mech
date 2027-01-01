"""Locate each reached shared-prefix loop in an exact compiler Object."""
from collections import Counter
from pathlib import Path
import re
import runpy
from common import HERE, SCRATCH, read

api = runpy.run_path(str(HERE/'count-native.py'))


def identify(path, groups):
    path=Path(path)
    obj=path/'entry.o'
    (phase,)=read(path/'entry.metadata.json')['numeric_phases']
    symbol=phase['symbol']
    start=api['MACH']['symbol'](HERE,str(obj),symbol)
    end=start+phase['code_bytes']
    code=api['disassemble'](obj)
    loops=[]
    for addr,op in code.items():
        if not start <= addr < end or op['op'] not in ('cbnz','b.ne'):
            continue
        target=re.search(r'0x([0-9a-f]+).*<_' + symbol,op['args'])
        if not target:
            continue
        at=int(target[1],16)
        if not start <= at < addr:
            continue
        body={i:code[i] for i in range(at,addr+4,4)}
        counts=Counter(op['op'] for op in body.values())
        loads=sum(x['args'].startswith('q')*(2 if x['op']=='ldp' else 1)
                  for x in body.values() if x['op'] in ('ldr','ldur','ldp'))
        if counts['fmul.2d']==4*groups and counts['fadd.2d']==4*groups and loads == 5*groups:
            loops.append((at,addr,body))
    assert len(loops)==1,(obj,[(a,b) for a,b,_ in loops])
    return phase,loops[0]


if __name__=='__main__':
    import sys
    phase,(at,end,body)=identify(sys.argv[1],int(sys.argv[2]))
    print(phase['code_bytes'],hex(at),hex(end),len(body))
    for pc,op in body.items():
        print(hex(pc),op['op'],op['args'])
