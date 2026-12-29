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
    probe=(stem==candidate and '--preview' in sys.argv)
    root=Path(stem+'-probe-objects',key) if probe else Path(stem+'-qualified',key,'original')
    obj=root/'entry.o'
    meta=read(root/'entry.metadata.json')
    cfg,=meta['ordered_float_range_folds']
    rank=3
    assert cfg['outer_trip_limit']==27 and cfg.get('clipped_rank')==rank
    assert digest(obj)==meta['object_sha256']
    if not probe:assert digest(obj)==digest(root.parent/'decoded/entry.o')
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
    # Identify the conditional branches after entering a clipped coordinate.
    [div]=[pc for pc,(op,args) in code.items() if op=='fdiv.2d']
    at=max(pc for pc,(op,args) in code.items() if op=='mov.16b' and pc<div-150)+4
    fixed=min(pc for pc,(op,args) in code.items() if op=='ldr' and args.startswith('d') and pc>at)
    branches=[(i,op,int(args.split()[0],16)-origin) for i,(op,args) in code.items() if at<=i<fixed and op.startswith('b.')]
    before=(stem==prior)
    assert [op for _,op,_ in branches]==(['b.lo','b.hs','b.hs','b.ls'] if before else ['b.ls','b.eq']),branches
    guards=[(i,to) for i,_,to in branches if to<=fixed]
    empty=[(i,to) for i,_,to in branches if to>fixed]
    assert len(guards)==(3 if before else 1) and len(empty)==1
    assert all(code[to-4][0]=='b' and int(code[to-4][1].split()[0],16)-origin>fixed for i,to in guards)
    assert sum(op=='ldr' and arg.startswith('x') and '[sp' not in arg for i,(op,arg) in code.items() if at<=i<fixed)==1
    if not before:
        assert any(code[i][0]=='msub' for i in range(at,fixed,4))
        [admit]=[i for i,(op,args) in code.items() if at-64<i<at and op=='b.hs' and int(args.split()[0],16)-origin<at]
        assert code[admit-4][0]=='ccmp'
        ret['entry_guard']=admit
    ret['producer']=dict(lo=at,hi=fixed-4,branches=branches,safety_branches=guards,empty=empty)
    visited=[]
    cursor=at
    while cursor<fixed:
        assert cursor>=at and cursor not in visited
        visited.append(cursor)
        cursor=dict(guards).get(cursor,cursor+4)
    assert cursor==fixed
    ops=[code[i][0] for i in visited]
    if before:
        assert ops.count('sub')>=5
    else:
        assert ops[:2]==['add','add'] and not any(x in ops for x in ('sub','lsl','madd'))
    ret['producer']['passed_nonempty']=dict(instructions=len(ops),ops=ops,stack=sum('[sp' in code[i][1] for i in visited))
    regions.append(ret['producer'])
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
    return dict(points=sum(counts),spans=spans,nonempty=nonempty,guard_misses=miss,members=members,skips=skips,active=members-skips,pairs=packed,short=short,tails=tails,unresolved=unresolved,packed_fraction=2*packed/(members-skips))
results={}
for size in ('small','stock','large'):
    a,b=[inspect(label,size) for label in (prior,candidate)]
    c=census(size)
    assert a['pair']['instructions']==b['pair']['instructions'] and a['scalar']['instructions']==b['scalar']['instructions']
    c['safety_before']=2*c['spans']+c['nonempty']
    c['safety_after']=c['points']+c['spans']
    assert c['nonempty']==c['spans']
    c['header_before'],c['header_after']=[x['producer']['passed_nonempty']['instructions']*c['spans'] for x in (a,b)]
    print(size,'range producer instructions',c['header_before'],'->',c['header_after'],'paired and scalar terms',2*c['pairs'],c['members']-2*c['pairs'])
    print(size, c['spans'],'spans,',c['nonempty'],'nonempty,',c['points'],'active origins, safety branches before/after',c['safety_before'],c['safety_after'],flush=True)
    results[size]=dict(before=a,after=b,traversal=c)
    print('arithmetic loop sizes',b['pair']['instructions'],b['scalar']['instructions'])
    if plan:
        print('scalar, paired, producer sample shares',[[[round(n/z[0],4) for n in z[1:]] for z in role['samples']] for role in [a,b]])
write(Path(candidate+'-proof/results.json'),results)
