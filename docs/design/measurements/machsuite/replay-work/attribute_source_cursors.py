"""Measure the selection loop in each exact object, timed linkage and sampled linkage."""
from pathlib import Path
from collections import Counter
from recover_workers import read,write,digest
from profile_radix_hot_paths import OBJDUMP
from attribute_window import decode,loops
import subprocess,re,sys
prev,s=sys.argv[1:]
probe=Path(s+'-probe-objects')
status=read(probe/'results.json')
assert len(status)==30 and all(k.startswith('merge/')==v['changed'] for k,v in status.items())
out=Path(s+'-proof')
plan=Path(s+'-matched','plan.json')
timed=read(plan)['actors'] if plan.is_file() else None
def loop(text):
    a=decode(text)
    options=[]
    for lo,hi,h in loops(a):
        if hi-lo>130 or h['str']!=1 or not h['csel']:continue
        source=[pc for pc in range(lo,hi+1,4) if a[pc][0] in ('ldr','ldur') and '[sp' not in a[pc][1]]
        if len(source)==2:options.append((lo,hi,h))
    [(lo,hi,h)]=options
    bits=re.findall(r'(?m)^[ \t]*[a-f0-9]+:[ \t]+([a-f0-9]{8})[ \t]+',text)
    assert len(a)==len(bits)
    return dict(lo=lo,hi=hi,ops=dict(h),instructions=sum(h.values()),stack=sum('[sp' in a[pc][1] for pc in range(lo,hi+1,4)),bits=bits[lo//4:hi//4+1])
def inspect(size,role,folder,profile):
    meta=read(folder/'entry.metadata.json')
    [selection]=meta['ordered_selection_runs']
    work=out/size
    work.mkdir(parents=True,exist_ok=True)
    def disasm(path,lane):
        text=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',str(path)],text=True)
        (work/(role+'-'+lane+'.asm')).write_text(text)
        return loop(text)
    info=disasm(folder/'entry.o','object')
    info.update(sha=digest(folder/'entry.o'),root_bytes=meta['code_bytes'],frame=meta['stack_bytes'],selection=selection)
    assert info['sha']==meta['object_sha256']
    if timed:
        for lane in ('entry','whole'):
            actor=timed[lane]['merge/'+size][role]
            exe=Path(actor['path'])/actor['binary']
            assert digest(exe)==actor['binary_sha256']
            assert disasm(exe,lane)['bits']==info['bits']
    if (profile.parent/'results.json').is_file():
        assert digest(profile/'entry.o')==info['sha']
        sample=loop((profile/'mech-entry.asm').read_text())
        assert sample['bits']==info['bits']
        info['samples']={}
        for period in (173,277):
            hits=Counter()
            for line in (profile/f'mech-{period}.samples').read_text().splitlines():
                if line.startswith('1 '):
                    _,n,pc,_,_=line.split(' ',4)
                    hits[int(pc)]+=int(n)
            current=sum(n for pc,n in hits.items() if sample['lo']<=pc<=sample['hi'])
            assert current>0
            info['samples'][period]=dict(total=sum(hits.values()),body=current)
    return info
data={}
for size in ('small','stock','large'):
    a=inspect(size,'A',Path(prev+'-qualified/merge',size,'original'),Path('paired-terms-merge-profile',size))
    b=inspect(size,'B',probe/'merge'/size,Path(s+'-merge-profile',size))
    c=decode(Path('paired-terms-merge-profile',size,'c-profile.asm').read_text())
    cd=[sum(h.values()) for lo,hi,h in loops(c) if hi-lo<100 and h['csel'] and h['str']==1]
    assert a['selection']==b['selection'] and a['stack']==2
    print(size,'loop',a['instructions'],b['instructions'],cd,'stack',a['stack'],b['stack'],'body',a['root_bytes'],b['root_bytes'],'frame',a['frame'],b['frame'],b['ops'])
    for row in [a,b]:
        if 'samples' in row:print('loop %',[round(100*v['body']/v['total'],1) for v in row['samples'].values()])
    data[size]=dict(before=a,after=b,clang=cd)
write(out/'results.json',data)
