"""Attribute the exact paired body in the object, matched measurement and profile."""
from pathlib import Path
from collections import Counter
from recover_workers import read,write,digest
from profile_radix_hot_paths import OBJDUMP
from attribute_window import decode,loops
import re,subprocess,sys

prev,stem=sys.argv[1:]
probe=Path(stem+'-probe-objects')
status=read(probe/'results.json')
assert len(status)==30 and all(key.startswith('md/')==v['changed'] for key,v in status.items())
proof=Path(stem+'-knn-proof')
matched=Path(stem+'-matched')
timed=read(matched/'plan.json')['actors'] if (matched/'plan.json').is_file() else None
def body(text,op,groups=1):
    asm=decode(text)
    choices=sorted((hi-lo,lo,hi,ops) for lo,hi,ops in loops(asm) if ops[op]==groups)
    _,lo,hi,ops=choices[0]
    bits=re.findall(r'(?m)^[ \t]*[a-f0-9]+:[ \t]+([a-f0-9]{8})[ \t]+',text)
    assert len(bits)==len(asm)
    cold=[]
    if op=='fdiv.2d':
        for pc in range(lo,hi,4):
            inst,arg=asm[pc]
            if inst=='b.lo':
                dest=int(re.search(r'\+0x([0-9a-f]+)>',arg)[1],16)
                if pc<dest<=hi:
                    # Guard success jumps over the spill and ordinary retry.
                    assert asm[dest-4][0]=='b' and int(re.search(r'\+0x([0-9a-f]+)>',asm[dest-4][1])[1],16)>hi
                    cold.extend(range(pc+4,dest,4))
        ops=Counter(asm[i][0] for i in range(lo,hi+1,4) if i not in cold)
    return dict(cold=cold,branches=sum(n for op,n in ops.items() if op.startswith(('b.','cb','tb')) or op=='b'),instructions=sum(ops.values()),bounds=[lo,hi],stack=sum('[sp' in asm[i][1] for i in range(lo,hi+1,4) if i not in cold),ops=dict(ops),words=bits[lo//4:hi//4+1])
def inspect(folder,role,name,size,field):
    base=proof/size
    base.mkdir(parents=True,exist_ok=True)
    def asm(path,label):
        raw=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',path],text=True)
        (base/(role+'-'+label+'.asm')).write_text(raw)
        return body(raw,field,2)
    info=asm(folder/'entry.o','object')
    meta=read(folder/'entry.metadata.json')
    info.update(sha256=digest(folder/'entry.o'),root_bytes=meta['code_bytes'],frame_bytes=meta['stack_bytes'])
    assert info['sha256']==meta['object_sha256']
    [fold]=meta['ordered_float_range_folds']
    assert fold['streams']==4 and fold['accumulators']==3
    info['fold']=fold
    if timed:
        for lane in ('whole','entry'):
            timed_row=timed[lane]['md/'+size][role]
            binary=Path(timed_row['path'])/timed_row['binary']
            assert digest(binary)==timed_row['binary_sha256']
            assert asm(binary,lane)['words']==info['words']
    profile=Path(('double-gather' if role=='A' else name)+'-knn-profile',size)
    if (profile.parent/'results.json').is_file():
        rec=read(profile.parent/'results.json')[size]
        assert rec['object_sha256']==info['sha256']
        prof=body((profile/'mech-entry.asm').read_text(),field,2)
        assert prof['words']==info['words']
        lo,hi=prof['bounds']
        info['samples']={}
        for period in (173,277):
            samples=Counter()
            for line in (profile/f'samples-{period}.txt').read_text().splitlines():
                if line.startswith('1 '):
                    _,n,pc,_,_=line.split(' ',4)
                    samples[int(pc)]+=int(n)
            inner=sum(n for pc,n in samples.items() if lo<=pc<=hi and pc not in info['cold'])
            assert inner>0
            info['samples'][period]=dict(total=sum(samples.values()),inner=inner,stack=rec['samples'][f'mech-{period}']['stack_samples'])
    return info
outputs={}
for size in ('small','stock','large'):
    a=inspect(Path(prev+'-qualified/md',size,'original'),'A',prev,size,'fdiv.2d')
    b=inspect(probe/'md'/size,'B',stem,size,'fdiv.2d')
    c=body(Path('double-gather-knn-profile',size,'frozen-c.asm').read_text(),'fdiv')
    first,second=map(Counter,[a['ops'],b['ops']])
    assert all(first[k]==second[k] for k in ['fmul.2d','fdiv.2d','fsub.2d'])
    assert first['fadd']==12 and second['fadd']==4
    assert first['fadd']+2*first['fadd.2d']==second['fadd']+2*second['fadd.2d']
    assert second['uzp1.2d']==second['uzp2.2d']==2
    print('branches, stack and keys',[(m['branches'],m['stack'],m['ops'].get('ldp'),m['ops'].get('ccmp')) for m in (a,b)])
    assert first['zip1.2d']==second['zip1.2d']==6
    assert a['branches']==b['branches']==2 and first['ldp']==second['ldp']==2
    assert all('fmadd' not in op and 'fmla' not in op for op in second)
    assert a['fold']==b['fold']
    n=len(read(Path('cases/md',size,'typed-inputs.json'))['neighbors']['values'])
    rows=len(read(Path('cases/md',size,'typed-inputs.json'))['xs']['values'])
    assert n==rows*a['fold']['indexed_stride'] and (n//rows)%4==0 and rows==b['fold']['entry_checked_rows']
    outputs[size]=dict(before=a,after=b,clang=c,terms=n,rows=rows,loop_trips=[n//4,n//4],loop_instructions=[n//4*a['instructions'],n//4*b['instructions']],loop_branches=[n//2,n//2])
    print(size,'four terms',a['instructions'],b['instructions'],4*c['instructions'],'stack',b['stack'],'bytes',a['root_bytes'],b['root_bytes'],'frame',a['frame_bytes'],b['frame_bytes'])
    for row in [a,b]:
        if 'samples' in row:print('  loop/stack %',[[round(100*s[t]/s['total'],1) for t in ['inner','stack']] for s in row['samples'].values()])
write(proof/'results.json',outputs)
