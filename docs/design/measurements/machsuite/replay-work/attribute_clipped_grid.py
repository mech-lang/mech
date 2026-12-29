"""Compare scheduled coordinate visits and reached numeric loops on the frozen grids."""
from pathlib import Path
from recover_workers import digest, read, write
from profile_radix_hot_paths import OBJDUMP
from attribute_score_row import instructions
from attribute_float_range import loop
from itertools import product
import subprocess,sys, re
prior, candidate='affine-grid','clipped-grid'
plan=read(Path(candidate+'-matched/plan.json')) if '--profile' in sys.argv else None
def inspect(stem,size):
    key='md-grid/'+size
    root=Path(stem+'-qualified',key,'original')
    obj=root/'entry.o'
    meta=read(root/'entry.metadata.json')
    cfg,=meta['ordered_float_range_folds']
    rank=3 if stem==candidate else None
    assert cfg['outer_trip_limit']==27 and cfg.get('clipped_rank')==rank
    assert digest(obj)==meta['object_sha256']==digest(root.parent/'decoded/entry.o')
    folder=Path(candidate+'-proof',size,stem)
    folder.mkdir(parents=True,exist_ok=True)
    def body(exe,name):
        asm=folder/(name+'.asm')
        asm.write_text(subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',exe],text=True))
        return asm
    origin,code=instructions(body(obj,'entry'))
    first,last,inner=loop(origin, code)
    backs=[(pc,int(a.split()[0],16)-origin) for pc,(op,a) in code.items() if last<pc<last+100 and op in ('b','b.lo','b.ne') and a.startswith('0x') and 0<first-(int(a.split()[0],16)-origin)<700]
    assert len(backs)==(rank or 1) and len(set(dest for pc,dest in backs))==1
    left=backs[0][1]
    right=backs[-1][0]
    ops=[op for pc,(op,a) in code.items() if left<=pc<first]
    assert not ('udiv' in ops or 'sdiv' in ops)
    assert ops.count('umulh')==(0 if rank else 3)
    assert ops.count('msub')==(0 if rank else 2)
    ret=dict(sha256=digest(obj),code_bytes=meta['code_bytes'],stack_bytes=meta['stack_bytes'],clipped_rank=rank,
                  high_multiplications=ops.count('umulh'),remainder_msubs=ops.count('msub'),
                  outer_loop=[left,right],inner_loop=[first,last],inner_instructions=len(inner),
                  inner_math=[op for op,_ in inner if op.startswith('f')])
    if plan:
        prof=Path(stem+'-md-profile',size)
        assert digest(prof/'entry.o')==digest(obj)
        def loop_words(path):
            words=re.findall(r'(?m)^\s*[0-9a-f]+:\s+([0-9a-f]{8})\s',path.read_text())
            assert len(words)>right//4
            return words[left//4:right//4+1]
        ref=loop_words(folder/'entry.asm')
        assert ref==loop_words(prof/'mech-entry.asm')
        for lane in ['entry','whole']:
            actor=plan['actors'][lane][key]['B' if rank else 'A']
            path=Path(actor['path'])/actor['binary']
            assert digest(path)==actor['binary_sha256']
            assert digest(path.parent/'entry.o')==digest(obj)
            assert loop_words(body(path,lane))==ref
        samples=[]
        for period in [173,277]:
            hits=[(int(s.split()[1]),int(s.split()[2])) for s in (prof/f'samples-{period}.txt').read_text().splitlines() if s.startswith('1 ')]
            all_hits=sum(n for n,_ in hits)
            inner_hits=sum(n for n,pc in hits if first<=pc<=last)
            outer_hits=sum(n for n,pc in hits if left<=pc<=right)
            assert outer_hits>inner_hits>0
            samples.append(dict(total=all_hits,inner=inner_hits,outer_including_inner=outer_hits))
        ret.update(samples=samples)
    return ret
def counts(size):
    cells=read(Path('cases/md-grid',size,'typed-fixture.json'))['inputs']['counts']['values']
    width=round(len(cells)**(1/3))
    domain=list(product(range(width),repeat=3))
    coords=dict(zip(domain,cells,strict=True))
    reached=valid=terms=0
    for p,n in coords.items():
        flat=[tuple(x+d for x,d in zip(p,t)) for t in product((-1,0,1),repeat=3)]
        clipped=list(product(*(range(max(x-1,0),min(x+2,width)) for x in p)))
        assert [q for q in flat if q in coords]==clipped
        reached+=n*len(flat)
        valid+=n*len(clipped)
        terms+=n*sum(coords[q] for q in clipped)
    return dict(particles=sum(cells),before=reached,after=valid,empty_skipped=reached-valid,member_visits=terms)
results={}
for size in ('small','stock','large'):
    a,b=[inspect(label,size) for label in (prior,candidate)]
    assert a['inner_math']==b['inner_math']
    c=counts(size)
    results[size]=dict(before=a,after=b,traversal=c)
    print(size,c,'inner operations',a['inner_instructions'],b['inner_instructions'])
    if plan:
        for p in [a,b]:
            print('inner %, other within range %',[(round(100*s['inner']/s['total'],1),round(100*(s['outer_including_inner']-s['inner'])/s['total'],1)) for s in p['samples']])
write(Path(candidate+'-proof/results.json'),results)
