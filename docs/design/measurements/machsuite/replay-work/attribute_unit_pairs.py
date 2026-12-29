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
def loop(text,joined):
    a=decode(text)
    options=[]
    for lo,hi,h in loops(a):
        if hi-lo>130 or h['str']!=1 or not h['csel']:continue
        source=[pc for pc in range(lo,hi+1,4) if a[pc][0] in ('ldr','ldur') and '[sp' not in a[pc][1]]
        if len(source)==2:options.append((lo,hi,h))
    if joined:
        assert len(options)==2
        [(outer,back,ops)]=[(l,r,c) for l,r,c in loops(a) if 180<=r-l<=520 and c['csel']>=3 and c['str']>=5]
        [(lo,hi,h)]=[o for o in options if outer<=o[0]<=o[1]<=back]
        other=[(p,q) for p,q,_ in options if p!=lo][0]
        copies=[(p,q) for p,q,c in loops(a) if outer<=p<q<lo and c['str']==1]
        assert len(copies)==2 and not ops['bl'] and not ops['blr']
        # The two vector copies and the scalar tails are within the same
        # backedge. No descriptor or refcount access is on that backedge.
        assert all('[sp' in a[pc][1] or (any(p<=pc<=q for p,q in copies) or lo<=pc<=hi) or a[pc][0] not in ('ldr','ldur') or a[pc+4][0]=='str' for pc in range(outer,back+1,4))
    else:
        [(lo,hi,h)]=options
        outer,back=lo,hi
        copies=[]
        other=None
    bits=re.findall(r'(?m)^[ \t]*[a-f0-9]+:[ \t]+([a-f0-9]{8})[ \t]+',text)
    assert len(a)==len(bits)
    pairs=[(l,r,c) for l,r,c in loops(a) if r-l<100 and c['ldp']==1 and c['stp']==2 and c['csel']==2]
    pair=None
    if pairs:
        [(at,last,ops)]=pairs
        assert all('[sp' not in a[pc][1] for pc in range(at,last+4,4))
        pair=dict(start=at,stop=last,instructions=sum(ops.values()),ops=dict(ops),bits=bits[at//4:last//4+1])
    return dict(pair=pair,lo=lo,hi=hi,ops=dict(h),instructions=sum(h.values()),stack=sum('[sp' in a[pc][1] for pc in range(lo,hi+1,4)),bits=bits[outer//4:back//4+1],outer=outer,back=back,copies=copies,old_selection=other)
def inspect(size,role,folder,profile):
    meta=read(folder/'entry.metadata.json')
    [selection]=meta['ordered_selection_runs']
    [mirror]=meta['mirrored_copy_runs']
    joined=True
    if joined:
        [cycle]=meta['adjacent_span_cycles']
        assert cycle['copy_entry']==mirror['entry'] and cycle['selection_entry']==selection['entry']
        length=cycle['last']
        assert length==read(Path('cases/merge',size,'typed-inputs.json'))['items']['shape'][0]
        assert length&(length-1)==0 and cycle['maximum_width']==length//2
    else:
        assert not meta.get('adjacent_span_cycles')
    work=out/size
    work.mkdir(parents=True,exist_ok=True)
    def disasm(path,lane):
        text=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',str(path)],text=True)
        (work/(role+'-'+lane+'.asm')).write_text(text)
        return loop(text,joined)
    info=disasm(folder/'entry.o','object')
    info.update(sha=digest(folder/'entry.o'),root_bytes=meta['code_bytes'],frame=meta['stack_bytes'],selection=selection)
    assert info['sha']==meta['object_sha256']
    if joined:
        info.update(cycle=cycle,source_groups=length-1,source_cells=length*(length.bit_length()-1),widths=length.bit_length()-1,original_inner_admissions=2*(length-1),after_borrowed_first_group=length.bit_length()-1)
    assert (info['pair'] is not None)==(role=='B')
    if timed:
        for lane in ('entry','whole'):
            actor=timed[lane]['merge/'+size][role]
            exe=Path(actor['path'])/actor['binary']
            assert digest(exe)==actor['binary_sha256']
            actual=disasm(exe,lane)
            assert actual['bits']==info['bits'] and actual['pair']==info['pair']
    if (profile.parent/'results.json').is_file():
        assert digest(profile/'entry.o')==info['sha']
        sample=loop((profile/'mech-entry.asm').read_text(),joined)
        assert sample['bits']==info['bits'] and sample['pair']==info['pair']
        info['samples']={}
        for period in (173,277):
            hits=Counter()
            for line in (profile/f'mech-{period}.samples').read_text().splitlines():
                if line.startswith('1 '):
                    _,n,pc,_,_=line.split(' ',4)
                    hits[int(pc)]+=int(n)
            current=sum(n for pc,n in hits.items() if sample['lo']<=pc<=sample['hi'])
            assert current>0
            outer=sum(n for pc,n in hits.items() if sample['outer']<=pc<=sample['back'])
            old=sum(n for pc,n in hits.items() if joined and sample['old_selection'][0]<=pc<=sample['old_selection'][1])
            pair=sum(n for pc,n in hits.items() if sample['pair'] and sample['pair']['start']<=pc<=sample['pair']['stop'])
            info['samples'][period]=dict(total=sum(hits.values()),body=current,combined=outer,ordinary=old,pair=pair)
    return info
data={}
for size in ('small','stock','large'):
    a=inspect(size,'A',Path(prev+'-qualified/merge',size,'original'),Path(prev+'-merge-profile',size))
    b=inspect(size,'B',probe/'merge'/size,Path(s+'-merge-profile',size))
    c=decode(Path(prev+'-merge-profile',size,'c-profile.asm').read_text())
    cd=[sum(h.values()) for lo,hi,h in loops(c) if hi-lo<100 and h['csel'] and h['str']==1]
    assert a['selection']==b['selection'] and a['stack']==2
    print(size,'loop',a['instructions'],b['instructions'],cd,'stack',a['stack'],b['stack'],'body',a['root_bytes'],b['root_bytes'],'frame',a['frame'],b['frame'],b['ops'])
    for row in [a,b]:
        if 'samples' in row:print('loop %',[round(100*v['body']/v['total'],1) for v in row['samples'].values()])
    data[size]=dict(before=a,after=b,clang=cd,eligible_pairs_excluding_initial_borrow=a['cycle']['last']//2-1)
    print(size, b['pair']['ops'],b.get('samples',{}))
write(out/'results.json',data)
