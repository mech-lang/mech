"""Check the compiled column tiles in each of the two actors and independent profile executables."""
from inspect_affine_tiles import windows as column_loops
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
    rows,cols=inp['second-weights']['shape']
    assert rows==cols==64
    source=Path('cases',case,'main.mec').read_text()
    assert 'w2[r,c] - (a1[r] * d2[c]) * 0.01' in source
    steps=inp['examples']['shape'][0]
    base,words,code=asm(where/'entry.o',label+'-object',target)
    # The variable row with two explicitly scaled 512-byte strides is the
    # direct second-weights update, not the other reshaped traversals.
    [loop]=[pair for pair in column_loops(base,code)
            if sum('lsl #9' in code[i][1] for i in pair[2])==2]
    lo,hi,on,hist=loop
    width=2 if old else 4
    assert len(on)==(40 if old else 56)
    assert hist['fmul.2d']==2*width and hist['fsub.2d']==width
    assert hist['and.16b']==hist['cmeq.2d']==hist['orr.16b']==width
    assert hist['b.lo']==hist['b']==1 and hist['dup.2d']==2
    assert any(code[i][0]=='add' and code[i][1].endswith(f'#0x{width}') for i in on)
    assert not any(code[i][0].startswith(('fmadd','fmla','fmsub','fmls')) for i in on)
    accesses=Counter(code[i][0] for i in on if code[i][1].startswith('q') and '[sp' not in code[i][1])
    assert accesses==(Counter(ldr=3,str=2) if old else Counter(ldp=3,stp=2)),accesses
    reloads=sum('[sp' in code[i][1] for i in on)
    assert reloads==3
    passes=(rows//2)*(cols//width)
    assert passes*2*width==4096 and passes*hist['fmul.2d']*2==8192
    selected=set(on)
    windows=[dict(first=lo,last=hi,steady=on,instructions=len(on),histogram=dict(hist))]
    record=dict(object=h,frame=m['stack_bytes'],caller_bytes=m['code_bytes'],steps=steps,windows=windows,
                per_example=dict(loop_passes=passes,covered_cells=4096,steady_instructions=passes*len(on),
                stack_reloads=passes*reloads,source_load_instructions=passes*3,store_instructions=passes*2,
                source_load_bytes=passes*3*width*8,destination_bytes=passes*2*width*8,
                row_broadcasts=passes*2,branches=passes*2))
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
    assert a['per_example']['source_load_bytes']==b['per_example']['source_load_bytes']==49152
    assert a['per_example']['destination_bytes']==b['per_example']['destination_bytes']==32768
    print(case,[(v['steps'],v['caller_bytes'],v['frame'],v['per_example']['loop_passes'],v['per_example']['steady_instructions']) for v in (a,b)])
    if post:
        assert a['placement']==b['placement']
        print('matched addresses',a['placement'])
        print('steady loop share',[[round(hit['matched']*100/hit['total'],2) for hit in v['samples']] for v in [a,b]])
    rows[case]=dict(before=a,after=b)
write(Path(s+'-work.json'),rows)
