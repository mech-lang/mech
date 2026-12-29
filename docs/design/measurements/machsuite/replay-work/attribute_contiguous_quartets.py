"""Check the compiled row schedules in each of the two actors and independent profile executables."""
from inspect_quartets import backwards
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
symbol='mech_compact_closed_v2'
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
    assert h==m['object_sha256']
    inp=read(Path('cases',case,'typed-inputs.json'))
    w1,w2,w3=(tuple(inp[k]['shape']) for k in ('first-weights','second-weights','output-weights'))
    assert inp['examples']['shape'][1]==w1[1] and w3[1]==w2[0]==w2[1]==w1[0]
    source=Path('cases',case,'main.mec').read_text()
    assert source.count(' ** ')==5
    for sub in ['w1 ** example','w2 ** a1','w3 ** a2','backward ** d3','w2 ** d2']:
        assert sub in source
    sites=[w1,w2,w3,w3[::-1],w2]
    steps=inp['examples']['shape'][0]
    counts=sum(r//4*k for r,k in sites)
    full=sum(r//4*(k//2) for r,k in sites)
    tails=sum(r//4*(k%2) for r,k in sites)
    assert counts==2*full+tails==2304
    base,words,code=asm(where/'entry.o',label+'-object',target)
    windows=[]
    selected=set()
    for lo,hi,hist in backwards(base,code):
        if hi-lo>=160:continue
        if old:
            if hist['fmul']!=4 or hist['fadd']!=4:continue
            [edge]=[pc for pc in range(lo,hi+4,4) if code[pc][0]=='b.lo']
            again=int(code[edge][1].split(' <')[0],16)-base
            assert edge<again<hi and code[hi][0]=='b'
            on=list(range(lo,edge+4,4))+list(range(again,hi+4,4))
            assert sum(code[pc][0]=='ldr' and code[pc][1].startswith('d') for pc in on)==5
            assert sum(code[pc][0]=='fmul' for pc in on)==sum(code[pc][0]=='fadd' for pc in on)==4
        else:
            if hist['fmul.2d']!=4 or hist['fadd.2d']!=4:continue
            assert hist==Counter(ldr=5,add=2,sub=1,cbnz=1,**{'fmul.2d':4,'fadd.2d':4,'uzp1.2d':2,'uzp2.2d':2}),hist
            on=list(range(lo,hi+4,4))
            assert all(code[pc][1].startswith('q') and '[sp' not in code[pc][1] for pc in on if code[pc][0]=='ldr')
            assert [code[pc][0] for pc in on if code[pc][0].startswith(('uzp','fadd'))]==['uzp1.2d','fadd.2d','uzp2.2d','fadd.2d']*2
        assert not any(code[pc][0].startswith(('fmadd','fmla','faddp')) for pc in on)
        windows.append(dict(first=lo,last=hi,steady=on,instructions=len(on),stack_reloads=sum('[sp' in code[pc][1] for pc in on)))
        selected.update(on)
    assert len(windows)==len(sites)
    record=dict(object=h,frame=m['stack_bytes'],caller_bytes=m['code_bytes'],steps=steps,sites=sites,
                per_example=dict(loop_passes=counts if old else full,odd_tails=0 if old else tails,
                covered_scalar_products=counts*4),windows=windows)
    if post:
        placement={}
        def check(dest,tag):
            origin,body,_=asm(dest,label+'-'+tag,target)
            assert all(words[off//4]==body[off//4] for off in selected)
            placement[tag]=origin
        for lane in ['entry','whole']:
            role=plan['actors'][lane][case][label]
            binary=Path(role['path'])/role['binary']
            assert digest(binary)==role['binary_sha256'] and digest(binary.parent/'entry.o')==h
            check(binary,lane)
        sample=Path(s+'-profile',case.split('/')[1],label)
        assert digest(sample/'entry.o')==h
        check(sample/'mech-entry','profile')
        assert placement['entry']==placement['profile']
        record['placement']=placement
        record['samples']=[]
        for period in (173,277):
            hits=Counter()
            for line in (sample/f'samples-{period}.txt').read_text().splitlines():
                if line.startswith('1 '):
                    _,n,offset,*_=line.split()
                    hits[int(offset)]+=int(n)
            active=[sum(hits[pc] for pc in w['steady']) for w in windows]
            assert sum(active)>0
            record['samples'].append(dict(period=period,by_loop=active,matched=sum(active),total=sum(hits.values())))
    return record

rows={}
for case in sorted(observed):
    if not observed[case]['changed']:continue
    a,b=[inspect(case,l) for l in 'AB']
    print(case,[(v['steps'],v['caller_bytes'],v['frame'],[w['instructions'] for w in v['windows']],[w['stack_reloads'] for w in v['windows']]) for v in (a,b)])
    print('per training step',a['per_example'],b['per_example'])
    if post:
        assert a['placement']==b['placement']
        print('matched addresses',a['placement'])
        print('steady loop share',[[round(hit['matched']*100/hit['total'],2) for hit in v['samples']] for v in [a,b]])
    rows[case]=dict(before=a,after=b)
write(Path(s+'-work.json'),rows)
