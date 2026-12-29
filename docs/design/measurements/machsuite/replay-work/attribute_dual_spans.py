"""Check two-output and fallback paths in both linked forms and both captured sampling runs."""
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
def loop(text,joined):
    a=decode(text)
    bits=re.findall(r'(?m)^[ \t]*[a-f0-9]+:[ \t]+([a-f0-9]{8})[ \t]+',text)
    assert len(bits)==len(a)
    def info(l,r,ops):
        code=[a[pc] for pc in range(l,r+4,4)]
        return dict(lo=l,hi=r,ops=dict(ops),instructions=sum(ops.values()),stack=sum('[sp' in args for _,args in code),bits=bits[l//4:r//4+1],loads=sum(op in ('ldr','ldur') and '[sp' not in args for op,args in code))
    circuits=[info(l,r,h) for l,r,h in loops(a) if r-l<180]
    single=[v for v in circuits if v['loads']==2 and v['ops'].get('str')==1 and v['ops'].get('csel',0)>=1]
    unit=[v for v in circuits if v['ops'].get('ldp')==1 and v['ops'].get('stp')==2 and v['ops'].get('csel')==2]
    twins=[v for v in circuits if v['loads']==4 and v['ops'].get('str')==2 and v['ops'].get('csel',0)>=4]
    assert len(unit)==1 and len(single)==2 and len(twins)==int(joined), (len(unit),len(single),len(twins))
    return dict(single=sorted(single,key=lambda v:v['lo']),unit=unit[0],twins=twins[0] if twins else None)

def inspect(size,role,folder,profile):
    meta=read(folder/'entry.metadata.json')
    [cycle]=meta['adjacent_span_cycles']
    n=cycle['last']
    assert n==read(Path('cases/merge',size,'typed-inputs.json'))['items']['shape'][0] and n&(n-1)==0
    assert cycle['maximum_width']==n//2
    target=out/size
    target.mkdir(parents=True,exist_ok=True)
    def disasm(file,label):
        text=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',str(file)],text=True)
        (target/f'{role}-{label}.asm').write_text(text)
        return loop(text,role=='B')
    code=disasm(folder/'entry.o','object')
    info=dict(sha=digest(folder/'entry.o'),root_bytes=meta['code_bytes'],frame=meta['stack_bytes'],cycle=cycle,code=code)
    assert info['sha']==meta['object_sha256']
    if timed:
        for lane in ('entry','whole'):
            actor=timed[lane]['merge/'+size][role]
            exe=Path(actor['path'])/actor['binary']
            assert digest(exe)==actor['binary_sha256']
            assert disasm(exe,lane)==code
    if (profile.parent/'results.json').is_file():
        assert digest(profile/'entry.o')==info['sha']
        assert loop((profile/'mech-entry.asm').read_text(),role=='B')==code
        info['samples']={}
        for period in (173,277):
            hits=Counter()
            for line in (profile/f'mech-{period}.samples').read_text().splitlines():
                if line.startswith('1 '):
                    _,count,pc,_,_=line.split(' ',4)
                    hits[int(pc)]+=int(count)
            def sample(r):
                return sum(h for p,h in hits.items() if r and r['lo']<=p<=r['hi'])
            info['samples'][period]=dict(total=sum(hits.values()),single=[sample(r) for r in code['single']],unit=sample(code['unit']),twins=sample(code['twins']))
            if role=='B': assert sample(code['twins'])>0
    return info
data={}
for size in ('small','stock','large'):
    a=inspect(size,'A',Path(prev+'-qualified/merge',size,'original'),Path(prev+'-merge-profile',size))
    b=inspect(size,'B',probe/'merge'/size,Path(s+'-merge-profile',size))
    n=b['cycle']['last']
    assert a['cycle']==b['cycle']
    c=decode(Path(prev+'-merge-profile',size,'c-profile.asm').read_text())
    clang=[sum(h.values()) for lo,hi,h in loops(c) if hi-lo<100 and h['csel'] and h['str']==1]
    count=n*(n.bit_length()-3)
    data[size]=dict(before=a,after=b,clang=clang,paired_cells=count,paired_iterations=count//2)
    print(size,'cells',count,'new instructions',b['code']['twins']['instructions'],'stack',b['code']['twins']['stack'],'single',[(r['instructions'],r['stack']) for r in b['code']['single']],'code',a['root_bytes'],b['root_bytes'],'frame',a['frame'],b['frame'])
    print(b.get('samples'))
write(out/'results.json',data)
