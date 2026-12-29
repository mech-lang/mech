"""Validate actual grouped quotient loops, caller geometry and placement in the timed workers."""
from profile_radix_hot_paths import OBJDUMP
from recover_workers import read,write,digest
from attribute_window import decode
from collections import Counter
from pathlib import Path
import re,subprocess,sys

p,s=sys.argv[1:3]
post='--profile' in sys.argv
observed=read(Path(s+'-probe-objects/results.json'))
assert len(observed)==30 and all(v['changed']==k.startswith('backprop/') for k,v in observed.items())
plan=read(Path(s+'-matched/plan.json')) if post else None
symbol='mech_compact_divide_by_scalar'
def asm(file,label,dest):
    text=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_'+symbol,file],text=True)
    (dest/(label+'.asm')).write_text(text)
    raw=re.findall(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+',text)
    return int(raw[0][0],16),[w for _,w in raw],decode(text)
def inspect(case,label):
    old=label=='A'
    target=Path(s+'-proof',case)
    target.mkdir(parents=True,exist_ok=True)
    where=Path(p+'-qualified',case,'original') if old else Path(s+'-probe-objects',case)
    h=digest(where/'entry.o')
    m=read(where/'entry.metadata.json')
    assert h==m['object_sha256'] and len(m['ordered_square_folds'])==len(m['pointwise_division_reuse'])==6
    shapes=[tuple(v) for v in [[64,13],[64,64],[3,64],[64,1],[64,1],[3,1]]]
    inp=read(Path('cases',case,'typed-inputs.json'))
    names=['first-weights','second-weights','output-weights','first-bias','second-bias','output-bias']
    assert all(tuple(inp[k]['shape'])==shape for k,shape in zip(names,shapes))
    steps=inp['examples']['shape'][0]
    counts=[r*c for r,c in shapes]
    pairs=sum(c//2 for c in counts)
    groups=0 if old else sum(c//8 for c in counts)
    leftovers=pairs-groups*4
    start,body,code=asm(where/'entry.o',label+'-object',target)
    def ops(start,stop):return Counter(code[at][0] for at in range(start,stop+4,4))
    def edge(at,end):
        assert int(code[at][1].split(' <')[0].split()[-1],16)==start+end
    record=dict(object=h,frame=m['stack_bytes'],caller_bytes=m['code_bytes'],steps=steps,helper_bytes=len(body)*4)
    if old:
        assert len(body)==23
        edge(0x18,0x3c)
        edge(0x58,0x10)
        pair=ops(0x10,0x18)+ops(0x3c,0x58)
        assert pair['dup.2d']==pair['fmov']==pair['fdiv.2d']==1
        normal=Counter()
    else:
        assert len(body)==52
        edge(0x28,0x34)
        edge(0x30,0x3c)
        edge(0x38,0x70)
        edge(0x6c,0x3c)
        edge(0x80,0xac)
        edge(0xcc,0x74)
        normal=ops(0x3c,0x6c)
        assert code[0x6c][0]=='b.ne'
        assert normal==Counter(add=3,ldp=2,stp=2,cmp=1,**{'b.ne':1,'fdiv.2d':4})
        assert all('[sp' not in code[x][1] for x in range(0x3c,0x70,4))
        assert all(code[q][1].split(', ')[-1]=='v1' for q in (0x48,0x4c,0x58,0x5c))
        assert ops(0,0x28)['dup.2d']==1 and code[0x14][1].startswith('v1,')
        pair=ops(0x74,0x80)+ops(0xac,0xcc)
        assert pair['dup.2d']==pair['fdiv.2d']==1
    total=Counter()
    for n in counts:
        full,remainder=(0,n) if old else divmod(n,8)
        if old:
            total+=ops(0,0xc)+ops(0x10,0x20)+ops(0x34,0x38)
            if n%2:total+=ops(0x24,0x30)
        else:
            total+=ops(0,0x28)+(ops(0x2c,0x30) if full else ops(0x34,0x38))
            total+=ops(0x70,0x8c)+ops(0xa4,0xa8)
            if n%2:total+=ops(0x90,0xa0)
        for op,num in normal.items():total[op]+=num*full
        for op,num in pair.items():total[op]+=num*(remainder//2)
    assert total['fdiv.2d']==pairs==2625
    assert total['fdiv']==1
    assert total['dup.2d']==(2625 if old else 7)
    assert not any(op.startswith(('frec','fmul','fmla')) for op in total)
    record.update(groups=groups,remaining_pairs=leftovers,dynamic=dict(total),instructions=sum(total.values()),
                  branches=sum(n for op,n in total.items() if op=='b' or op.startswith('b.')))
    if post:
        placement={}
        for lane in ['entry','whole']:
            role=plan['actors'][lane][case][label]
            binary=Path(role['path'])/role['binary']
            assert digest(binary)==role['binary_sha256'] and digest(binary.parent/'entry.o')==h
            addr,timed,_=asm(binary,label+'-'+lane,target)
            assert timed==body
            placement[lane]=addr
        sample=Path(s+'-profile',case.split('/')[1],label)
        assert digest(sample/'entry.o')==h
        addr,profiled,_=asm(sample/'mech-entry',label+'-profile',target)
        assert profiled==body
        placement['profile']=addr
        record['placement']=placement
        record['samples']=[]
        from check_sparse_placement import entry_address
        rel=addr-entry_address(sample/'mech-entry')
        for period in (173,277):
            hits=Counter()
            for line in (sample/f'samples-{period}.txt').read_text().splitlines():
                if line.startswith('1 '):
                    _,n,offset,*_=line.split()
                    hits[int(offset)]+=int(n)
            active=sum(n for pc,n in hits.items() if rel<=pc<rel+len(body)*4)
            assert active>0
            record['samples'].append((active,sum(hits.values())))
    return record

rows={}
for case in sorted(observed):
    if not observed[case]['changed']:continue
    a,b=[inspect(case,l) for l in 'AB']
    assert a['frame']==b['frame'] and a['caller_bytes']==b['caller_bytes']
    assert a['instructions']>b['instructions'] and a['branches']>b['branches']
    print(case,[(v['steps'],v['helper_bytes'],v['instructions'],v['branches'],v['dynamic']['dup.2d']) for v in [a,b]])
    if post:
        print('leaf address match',a['placement']==b['placement'],'same as sampled',[v['placement']['profile']==v['placement']['entry'] for v in (a,b)])
        print('sample share',[[round(x*100/n,2) for x,n in v['samples']] for v in [a,b]])
    rows[case]=dict(before=a,after=b)
write(Path(s+'-work.json'),rows)
