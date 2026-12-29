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
assert len(status)==30 and all(key.startswith(('md/','ellpack/'))==v['changed'] for key,v in status.items())
proof=Path(stem+'-knn-proof')
matched=Path(stem+'-matched')
timed=read(matched/'plan.json')['actors'] if (matched/'plan.json').is_file() else None
def body(text,op):
    asm=decode(text)
    choices=sorted((hi-lo,lo,hi,ops) for lo,hi,ops in loops(asm) if ops[op]==1)
    _,lo,hi,ops=choices[0]
    bits=re.findall(r'(?m)^[ \t]*[a-f0-9]+:[ \t]+([a-f0-9]{8})[ \t]+',text)
    assert len(bits)==len(asm)
    return dict(instructions=sum(ops.values()),bounds=[lo,hi],stack=sum('[sp' in asm[i][1] for i in range(lo,hi+1,4)),ops=dict(ops),words=bits[lo//4:hi//4+1])
def inspect(folder,role,name,size,field):
    base=proof/size
    base.mkdir(parents=True,exist_ok=True)
    def asm(path,label):
        raw=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',path],text=True)
        (base/(role+'-'+label+'.asm')).write_text(raw)
        return body(raw,field)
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
    profile=Path(('paired-terms' if role=='A' else name)+'-knn-profile',size)
    if (profile.parent/'results.json').is_file():
        rec=read(profile.parent/'results.json')[size]
        assert rec['object_sha256']==info['sha256']
        prof=body((profile/'mech-entry.asm').read_text(),field)
        assert prof['words']==info['words']
        lo,hi=prof['bounds']
        info['samples']={}
        for period in (173,277):
            samples=Counter()
            for line in (profile/f'samples-{period}.txt').read_text().splitlines():
                if line.startswith('1 '):
                    _,n,pc,_,_=line.split(' ',4)
                    samples[int(pc)]+=int(n)
            inner=sum(n for pc,n in samples.items() if lo<=pc<=hi)
            assert inner>0
            info['samples'][period]=dict(total=sum(samples.values()),inner=inner,stack=rec['samples'][f'mech-{period}']['stack_samples'])
    return info
outputs={}
for size in ('small','stock','large'):
    a=inspect(Path(prev+'-qualified/md',size,'original'),'A',prev,size,'fdiv.2d')
    b=inspect(probe/'md'/size,'B',stem,size,'fdiv.2d')
    c=body(Path('paired-terms-knn-profile',size,'frozen-c.asm').read_text(),'fdiv')
    first,second=map(Counter,[a['ops'],b['ops']])
    assert all(first[k]==second[k] for k in ['fmul.2d','fdiv.2d','fsub.2d','fadd.2d','fadd'])
    assert first['fmov']==first['mov.d']==second['zip1.2d']==3 and second['fadd']==6 and a['instructions']>b['instructions']
    assert all('fmadd' not in op and 'fmla' not in op for op in second)
    assert a['fold']==b['fold']
    n=len(read(Path('cases/md',size,'typed-inputs.json'))['neighbors']['values'])
    rows=len(read(Path('cases/md',size,'typed-inputs.json'))['xs']['values'])
    assert n==rows*a['fold']['indexed_stride'] and (n//rows)%2==0
    outputs[size]=dict(before=a,after=b,clang=c,terms=n,rows=rows)
    print(size,'two terms',a['instructions'],b['instructions'],2*c['instructions'],'stack',b['stack'],'bytes',a['root_bytes'],b['root_bytes'],'frame',a['frame_bytes'],b['frame_bytes'])
    for row in [a,b]:
        if 'samples' in row:print('  loop/stack %',[[round(100*s[t]/s['total'],1) for t in ['inner','stack']] for s in row['samples'].values()])
write(proof/'results.json',outputs)
