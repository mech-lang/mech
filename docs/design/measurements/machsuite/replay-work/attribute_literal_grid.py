"""Compare scheduled coordinate visits and reached numeric loops on the frozen grids."""
from pathlib import Path
from recover_workers import digest, read, write
from profile_radix_hot_paths import OBJDUMP
from attribute_score_row import instructions
from attribute_float_range import loop
from itertools import product
import subprocess,sys, re
prior,candidate=sys.argv[1:3]
plan=read(Path(candidate+'-matched/plan.json')) if '--profile' in sys.argv else None
def inspect(stem,size):
    key='md-grid/'+size
    root=Path(stem+'-qualified',key,'original')
    obj=root/'entry.o'
    meta=read(root/'entry.metadata.json')
    cfg,=meta['ordered_float_range_folds']
    rank=3
    assert cfg['outer_trip_limit']==27 and cfg.get('clipped_rank')==rank
    assert digest(obj)==meta['object_sha256']==digest(root.parent/'decoded/entry.o')
    folder=Path(candidate+'-proof',size,stem)
    folder.mkdir(parents=True,exist_ok=True)
    def body(exe,name):
        asm=folder/(name+'.asm')
        asm.write_text(subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',exe],text=True))
        return asm
    origin,code=instructions(body(obj,'object'))
    first,last,inner=loop(origin,code)
    def bodyinfo(lo,hi):
        group=[code[i] for i in range(lo,hi+4,4)]
        assert all('[sp' not in args for _,args in group)
        ops=[op for op,_ in group]
        return dict(lo=lo,hi=hi,instructions=len(group),ops=ops,
                    loads=sum(op=='ldr' for op in ops))
    scalar=bodyinfo(first,last)
    assert scalar['ops'][4:10]==['fcmp','b.ne','fcmp','b.ne','fcmp','b.eq']
    skip=int(inner[5][1].split()[0],16)-origin
    assert skip==first+40
    scalar['decisive_instructions']=len(inner)-4
    assert scalar['ops'].count('fadd')==5
    ret=dict(sha=digest(obj),size=meta['code_bytes'],frame=meta['stack_bytes'],scalar=scalar)
    regions=[scalar]
    if stem in (prior,candidate):
        [pc]=[i for i,(op,args) in code.items() if op=='fdiv.2d']
        [(lo,hi)]=[(int(args.split()[0],16)-origin,i) for i,(op,args) in code.items() if op in ('b.lo','b.ne','b') and i>pc and 0<pc-(int(args.split()[0],16)-origin)<180 and i-pc<180]
        pair=bodyinfo(lo,hi)
        ops=pair['ops']
        assert ops.count('fcmeq.2d')==1 and ops.count('fadd')==6 and ops.count('fdiv.2d')==1
        assert ops.count('fmul.2d')==scalar['ops'].count('fmul') and ops.count('fadd.2d')==2
        assert pair['loads']==scalar['loads']==3
        assert not any(op.startswith(('fmla','fms','fmadd')) for op in ops)
        pair['failed_guard']=ops.index('cbnz')+1
        prep=[(pc,*code[pc]) for pc in range(lo-108,lo,4)]
        pair['constants']=[(op,arg) for pc,op,arg in prep if op.startswith(('dup.','fmov','mov'))]
        ret['pair']=pair
        regions.append(pair)
    if plan:
        prof=Path(stem+'-md-profile',size)
        assert digest(prof/'entry.o')==digest(obj)
        def loop_words(path):
            words=re.findall(r'(?m)^\s*[0-9a-f]+:\s+([0-9a-f]{8})\s',path.read_text())
            return [[words[i//4] for i in range(r['lo'],r['hi']+4,4)] for r in regions]
        ref=loop_words(folder/'object.asm')
        assert ref==loop_words(prof/'mech-entry.asm')
        for lane in ['entry','whole']:
            actor=plan['actors'][lane][key]['B' if stem==candidate else 'A']
            path=Path(actor['path'])/actor['binary']
            assert digest(path)==actor['binary_sha256']
            assert digest(path.parent/'entry.o')==digest(obj)
            assert loop_words(body(path,lane))==ref
        ret['samples']=[]
        for period in [173,277]:
            hits=[(int(s.split()[1]),int(s.split()[2])) for s in (prof/f'samples-{period}.txt').read_text().splitlines() if s.startswith('1 ')]
            all_hits=sum(n for n,_ in hits)
            each=[sum(n for n,pc in hits if r['lo']<=pc<=r['hi']) for r in regions]
            assert all(n>0 for n in each)
            ret['samples'].append([all_hits,*each])
    return ret
def census(size):
    data=read(Path('cases/md-grid',size,'typed-fixture.json'))['inputs']
    counts=data['counts']['values']
    width=round(len(counts)**(1/3))
    xyz=list(zip(*(data[k]['values'] for k in ('xs','ys','zs')),strict=True))
    stride=len(xyz)//len(counts)
    assert len(xyz)==stride*len(counts) and width**3==len(counts) and max(counts)<=stride
    grid={loc:range(n*stride,n*stride+count) for n,(loc,count) in enumerate(zip(product(range(width),repeat=3),counts,strict=True))}
    miss=spans=members=packed=short=tails=unresolved=skips=nonempty=0
    for loc,points in grid.items():
        blocks=list(product(*(range(max(x-1,0),min(x+2,width)) for x in loc)))
        for point in points:
            for b in blocks:
                span=grid[b]
                spans+=1
                nonempty+=int(len(span)>0)
                members+=len(span)
                skips+=sum(xyz[q]==xyz[point] for q in span)
                if len(span)<2:short+=len(span)
                k=0
                while k+1<len(span):
                    if any(xyz[q][0]==xyz[point][0] for q in span[k:k+2]):
                        miss+=1
                        unresolved+=len(span)-k
                        break
                    packed+=1
                    k+=2
                else:
                    if len(span)>=2:tails+=len(span)-k
    assert members==2*packed+unresolved+short+tails and skips==sum(counts)
    return dict(spans=spans,nonempty=nonempty,guard_misses=miss,members=members,skips=skips,active=members-skips,pairs=packed,short=short,tails=tails,unresolved=unresolved,packed_fraction=2*packed/(members-skips))
results={}
for size in ('small','stock','large'):
    a,b=[inspect(label,size) for label in (prior,candidate)]
    c=census(size)
    left=a["pair"]["constants"]
    right=b["pair"]["constants"]
    for vals,expected in ((left,(3,0,6)),(right,(0,3,3))):
        observed=tuple(sum(op==name for op,_ in vals) for name in ('fmov','fmov.2d','dup.2d'))
        assert observed==expected,(size,vals,observed,expected)
    assert sum(any(s in args for s in ['#0x3ff0000000000000','#0x3ff8000000000000','#0x4000000000000000']) for op,args in left if op=='mov')==3
    assert [float(args.split('#')[1]) for op,args in right if op=='fmov.2d']==[1.,1.5,2.]
    c['literal_instructions_before']=9*c['nonempty']
    c['literal_instructions_after']=3*c['nonempty']
    print(size,c['nonempty'],'nonempty spans, literal instructions',c['literal_instructions_before'],c['literal_instructions_after'])
    c['saved_in_paired_body']=c['pairs']*(a['pair']['instructions']-b['pair']['instructions'])
    c['failed_guard_cost']=c['guard_misses']*b['pair']['failed_guard']
    results[size]=dict(before=a,after=b,traversal=c)
    print(size,c['pairs'],'pairs,',c['guard_misses'],'misses,',c['saved_in_paired_body'],'fewer instructions for completed pairs,',c['failed_guard_cost'],'in uncertain guards, excluding dispatch and tails',flush=True)
    if plan:
        print('scalar and paired sample shares',[[[round(n/z[0],4) for n in z[1:]] for z in role['samples']] for role in [a,b]])
write(Path(candidate+'-proof/results.json'),results)
