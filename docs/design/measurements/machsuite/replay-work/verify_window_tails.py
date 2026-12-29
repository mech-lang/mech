"""Measure the reached integer tail from the qualified object and fixture bounds."""
from pathlib import Path
from collections import Counter
from profile_radix_hot_paths import OBJDUMP
from attribute_window import decode,loops
from recover_workers import read,write,digest
import subprocess,sys,re

def describe(obj):
    asm=decode(subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_.Lfn6',obj],text=True))
    ops=Counter(op for code,(op,args) in asm.items())
    order=['mla.4s','mul.4s','mul','madd','sxtw','sshll.2d','sshll2.2d']
    return dict(counts={op:ops[op] for op in order},sha=digest(obj))
prev,stem=sys.argv[1:3]
cases=read(Path(stem+'-probe-objects/results.json'))
records={}
for name,item in cases.items():
    if not name.startswith('stencil'):
        assert not item['changed']
        continue
    params=Path('cases',name,'stencil.h').read_text()
    size=lambda axis:int(re.search(r'#define '+axis+r'_size\s+(\d+)',params)[1])-2
    two=name.startswith('stencil2d/')
    height=size('row') if two else size('col')*size('height')
    width=size('col') if two else size('row')
    rem=width%4
    assert bool(item['changed'])==(rem>0)
    a=describe(Path(prev+'-qualified',name,'original/entry.o'))
    b=describe(Path(stem+'-probe-objects',name,'entry.o'))
    if rem>0:
        copies=(2+height%2) if two else 1
        factors=8 if two else 1
        assert a['counts']['madd']==rem*factors*copies and a['counts']['sxtw']==rem*copies
        assert b['counts']['madd']==0 and b['counts']['sxtw']==0
        assert b['counts']['mla.4s']-a['counts']['mla.4s']==factors*copies
        assert b['counts']['sshll.2d']-a['counts']['sshll.2d']==copies
        assert b['counts']['sshll2.2d']-a['counts']['sshll2.2d']==copies
        print(name,'removed scalar outputs',rem*height,'extra vector groups',height,'overlap',height*(4-rem))
        records[name]=dict(before=a,after=b,interior_width=width,interior_rows=height,removed_scalar_cells=height*rem,extra_packed_groups=height,duplicate_private_stores=height*(4-rem))
    else:
        assert a==b
assert len(records)==6
write(Path(stem+'-tail-work.json'),records)
