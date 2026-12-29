"""Trace the successful offset addition across complete groups of independent counters."""
from profile_radix_hot_paths import OBJDUMP
from recover_workers import read,write,digest
from attribute_window import decode,loops
from collections import Counter
from pathlib import Path
import re,subprocess,sys

prev,stem=sys.argv[1:3]
post='--profile' in sys.argv
plan=read(Path(stem+'-matched/plan.json')) if post else None
probe=read(Path(stem+'-probe-objects/results.json'))
assert len(probe)==30 and all(k.startswith('radix/')==v['changed'] for k,v in probe.items())
def bodies(t,width,direct):
    m=decode(t)
    raw=re.findall(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+',t)
    begin=int(raw[0][0],16)
    words={int(a,16)-begin:w for a,w in raw}
    inner,=[(lo,hi)for lo,hi,c in loops(m)if hi-lo<70 and c['cmhi.2d']==c['umaxp.4s']==1 and c['cbz']==c['b.hs']==1]
    lo,hi=min([(lo,hi) for lo,hi,c in loops(m) if lo<inner[0] and hi>inner[1] and hi-lo<600 and c['cmhi.2d']==(1+width//2 if direct else 1)],key=lambda v:v[1]-v[0])
    assert m[hi][0]=='b'
    pc=lo
    hot=[]
    left=width//2
    while True:
        assert lo<=pc<=hi and len(hot)<300
        hot.append(pc)
        op,args=m[pc]
        take=op=='b'
        if direct:
            assert op in ('b.ne','cbnz','b.hs','b') or (not op.startswith('b') and op not in ('ret','cbz')),op
        else:
            if op=='cbz':
                assert inner[0]<=pc<=inner[1]
                take=True
            elif op=='b.hs':
                if pc==inner[1]:
                    left-=1
                    take=left>0
                else:take=pc==inner[1]+8
            elif op=='b.lo':assert pc<inner[0]
            else:assert op=='b' or (not op.startswith('b') and op not in ('ret','cbnz')),op
        if take:pc=int(re.search(r'\+0x([a-f0-9]+)>',args)[1],16)
        else:pc+=4
        if pc==lo: break
    success=[m[at] for at in hot]
    counts=Counter(op for op,args in success)
    assert all('[sp' not in args for op,args in success)
    reads=2*sum(op=='ldr' and args.startswith('q') for op,args in success)+4*counts['ldp']
    writes=2*counts['str']+4*counts['stp']
    assert reads==writes==width and counts['add.2d']==counts['cmhi.2d']==width//2,(reads,writes,counts)
    checks=counts['umaxp.4s']
    if direct:
        assert counts['cbnz']==checks==1 and counts['orr.16b']==width//2-1
        assert counts['ldp']==counts['stp']==width//4
        assert all(pc not in hot for pc in range(inner[0],inner[1]+1,4))
    else:assert counts['cbz']==checks==width//2 and left==0
    return dict(lo=lo,hi=hi,hot=hot,ops=dict(counts),instructions=len(hot),width=width,reads=reads,writes=writes,
            checks=checks,branches=sum(n for op,n in counts.items() if op.startswith('b.') or op in ('cbz','cbnz','b')),
            bytes=''.join(words[i] for i in range(lo,hi+4,4)))

def dump(src,out,width,direct):
    asm=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',src],text=True,stderr=subprocess.PIPE)
    out.write_text(asm)
    return bodies(asm,width,direct)

def inspect(key,stage):
    name=[prev,stem][stage]
    role='AB'[stage]
    size=key.split('/')[1]
    dest=Path(stem+'-proof',key)
    dest.mkdir(parents=True,exist_ok=True)
    where=Path(prev+'-qualified',key,'original') if not stage else Path(stem+'-probe-objects',key)
    meta=read(where/'entry.metadata.json')
    obj=where/'entry.o'
    [group]=meta['grouped_add_runs']
    [h]=meta['indexed_histogram_runs']
    width=group['group_width']
    assert h['last']==group['last'] and h['last']%width==0 and h['last']<2**62
    mec=Path('cases',key,'main.mec').read_text()
    assert 'counts, starts, shift, 1u64)' in mec and 'shift + 2u64' in mec and 'shift >= 32u64' in mec
    assert 'counts := [0u64' in mec and f'starts[(i - 1u64) / {width}u64 + 1u64]' in mec
    # A local prefix plus the preceding total cannot exceed the number
    # of successful increments in this pass. No unsigned wrap can occur.
    hot=dump(obj,dest/(role+'-object.asm'),width,stage)
    record=dict(loop=hot,segments=h['last']//width,items=h['last'],passes=16,sha=digest(obj),entry_bytes=meta['code_bytes'],stack_bytes=meta['stack_bytes'])
    assert record['sha']==meta['object_sha256']
    if post:
        path=Path(name+'-radix-profile',size)
        assert digest(path/'entry.o')==record['sha']
        prof=bodies((path/'mech-entry.asm').read_text(),width,stage)
        assert prof==hot
        for lane in ['entry','whole']:
            actor=plan['actors'][lane][key][role]
            exe=Path(actor['path'])/actor['binary']
            assert digest(exe)==actor['binary_sha256'] and digest(exe.parent/'entry.o')==record['sha']
            assert dump(exe,dest/(role+'-'+lane+'.asm'),width,stage)==hot
        shares=[]
        for period in (173,277):
            hits=Counter()
            for line in (path/f'mech-{period}.samples').read_text().splitlines():
                kind,n,pc,_,symbol=line.split(' ',4)
                if kind=='1':hits[int(pc)]+=int(n)
            active=sum(hits[i] for i in set(hot['hot']))
            assert active>0
            shares.append(dict(total=sum(hits.values()),period=period,active=active))
        record['samples']=shares
    return record
results={}
for key,entry in probe.items():
    if not entry['changed']:continue
    a,b=[inspect(key,i) for i in [0,1]]
    assert a['items']==b['items']
    x,y=[o['loop'] for o in [a,b]]
    assert x['instructions']>y['instructions'] and x['reads']==y['reads'] and x['writes']==y['writes']
    print(key,'instructions',x['instructions'],y['instructions'],'branches',x['branches'],y['branches'],'segments',b['passes']*b['segments'],'overflow checks',x['checks'],y['checks'])
    if post:
        print('sampled %',[[round(100*s['active']/s['total'],1) for s in v['samples']] for v in (a,b)])
    results[key]=dict(before=a,after=b)
write(Path(stem+'-work.json'),results)
