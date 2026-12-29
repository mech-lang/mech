"""Recover each comparison path from the timed objects and all three numeric fixtures."""
from pathlib import Path
from itertools import product
from collections import Counter
import subprocess
from recover_workers import read, digest, write
from attribute_score_row import instructions
from attribute_float_range import loop

stem='fold-branches'
baseline='nested-fold'
out=Path(stem+'-census')
out.mkdir()
facts={}
def loops(label,size):
    source=Path(label+'-qualified','md-grid',size,'original')
    obj=source/'entry.o'
    target=out/(label+'-'+size+'.asm')
    with target.open('x') as f:
        subprocess.run(['/opt/homebrew/opt/llvm/bin/llvm-objdump',
              '--disassemble-symbols=_mech_compact_closed_v2',obj],stdout=f,check=True)
    metadata=read(source/'entry.metadata.json')
    assert digest(obj)==metadata['object_sha256']
    origin,asm=instructions(target)
    first,last,body=loop(origin,asm)
    positions=range(first,last+4,4)
    ops=[op for op,arg in body]
    active=next(pc for pc in positions if asm[pc][0]=='fsub')
    latch=next(pc for pc in positions if pc>active and asm[pc][0]=='add')
    assert all('[sp' not in asm[pc][1] for pc in positions)
    assert ops.count('fcmp')==3 and ops.count('ldr')==3
    arithmetic=[asm[pc][0] for pc in range(active,latch,4)]
    paths={}
    if label==baseline:
        assert ops.count('fmov')==3 and ops.count('cset')==3
        assert asm[active-4][0]=='cbnz' and int(asm[active-4][1].split(', ')[1].split()[0],16)==origin+latch
        paths={n:len(body)-(len(arithmetic) if n==3 else 0) for n in range(4)}
    else:
        assert ops.count('fmov')==ops.count('cset')==0
        assert all(arg.startswith('d') for op,arg in body if op=='ldr')
        branches=[pc for pc in range(first,active,4) if asm[pc][0].startswith('b.')]
        assert len(branches)==3
        for i,pc in enumerate(branches):
            assert asm[pc-4][0]=='fcmp'
            assert asm[pc][0]==('b.ne' if i<2 else 'b.eq')
            assert int(asm[pc][1].split()[0],16)==origin+(active if i<2 else latch)
            paths[i]=len(body)-(active-pc-4)//4
        paths[3]=len(body)-len(arithmetic)
    return dict(sha256=digest(obj),frame=metadata['stack_bytes'],code_bytes=metadata['code_bytes'],
        span=[first,last],full=len(body),instructions=paths,arithmetic=arithmetic)
for size in ('small','stock','large'):
    before,after=[loops(label,size) for label in (baseline,stem)]
    assert before['arithmetic']==after['arithmetic']
    data=read(Path('cases','md-grid',size,'typed-fixture.json'))['inputs']
    counts=data['counts']['values']
    width=round(len(counts)**(1/3))
    coords=list(zip(*(data[key]['values'] for key in ('xs','ys','zs')),strict=True))
    cells,rem=divmod(len(coords),len(counts))
    assert not rem and width**3==len(counts) and max(counts)<=cells
    histogram=Counter()
    for i,(x,y,z) in enumerate(product(range(width),repeat=3)):
        for p in coords[i*cells:i*cells+counts[i]]:
            for dx,dy,dz in product((-1,0,1),repeat=3):
                xx,yy,zz=x+dx,y+dy,z+dz
                if not all(0<=k<width for k in (xx,yy,zz)): continue
                j=(xx*width+yy)*width+zz
                for q in coords[j*cells:j*cells+counts[j]]:
                    leading=next((k for k in range(3) if p[k]!=q[k]),3)
                    histogram[leading]+=1
    visits=sum(histogram.values())
    assert visits==read(Path('float-range-md-census.json'))[size]['members']
    for item in [before,after]:
        item['dynamic_instructions']=sum(item['instructions'][k]*n for k,n in histogram.items())
    facts[size]=dict(before=before,after=after,equal_prefix_counts=dict(histogram),
        visits=visits,removed_moves=3*visits,comparisons=[3*visits,sum(min(3,k+1)*n for k,n in histogram.items())])
    print(size,dict(histogram),before['instructions'],after['instructions'],facts[size]['comparisons'],
          [v['dynamic_instructions'] for v in (before,after)],flush=True)
write(out/'results.json',facts)
