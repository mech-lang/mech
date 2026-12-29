"""Count reached counter and destination instructions on successful continuing groups."""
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
    inner,=[(lo,hi)for lo,hi,c in loops(m)if hi-lo<66 and c['cbz']==c['adds']==c['str']==c['b.lo']==1]
    lo,hi=min([(lo,hi) for lo,hi,c in loops(m) if lo<inner[0] and hi>inner[1] and hi-lo<512 and c['orr']==(width-1 if direct else 0)],key=lambda v:v[1]-v[0])
    assert m[hi][0]=='b'
    pc=lo
    hot=[]
    left=width-1
    while True:
        assert lo<=pc<=hi and len(hot)<300
        hot.append(pc)
        op,args=m[pc]
        take=False
        if op=='b':take=True
        elif op=='b.ne':
            assert direct
        elif op=='b.ls':
            assert direct
            take=True
        elif op=='cbz':
            assert not direct
            take=True
        elif op=='b.lo':
            assert not direct
            left-=1
            take=left>0
        else:
            assert op not in ('ret','bl','blr') and (not op.startswith('b.') or op=='b.hs'),op
        if take:
            pc=int(re.search(r'\+0x([a-f0-9]+)>',args)[1],16)
        else:pc+=4
        if pc==lo:break
    success=[m[at] for at in hot]
    counts=Counter(op for op,args in success)
    assert all('[sp' not in args for op,args in success)
    reads=counts['ldr']+2*counts['ldp']
    writes=counts['str']+2*counts['stp']
    assert reads==width and writes==width-1,(reads,writes)
    if direct:
        assert counts['cbz']==counts['adds']==0 and counts['b.ls']==1 and counts['orr']==width-1
        assert counts['ldp']==width//2 and counts['stp']==(width-1)//2
        assert all(pc not in hot for pc in range(inner[0],inner[1]+1,4))
    else:assert counts['cbz']==counts['adds']==width-1 and left==0
    return dict(lo=lo,hi=hi,hot=hot,ops=dict(counts),instructions=len(hot),width=width,reads=reads,writes=writes,
            checks=counts['cbz']+counts['b.ls'],branches=sum(n for op,n in counts.items() if op.startswith('b.') or op in ('cbz','b')),
            bytes=''.join(words[i] for i in range(lo,hi+4,4)))

def dump(src,out,width,direct):
    asm=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',src],text=True,stderr=subprocess.PIPE)
    out.write_text(asm)
    return bodies(asm,width,direct)

def inspect(key,stage):
    name=['counter-bits',stem][stage]
    role='AB'[stage]
    size=key.split('/')[1]
    dest=Path(stem+'-proof',key)
    dest.mkdir(parents=True,exist_ok=True)
    where=Path(prev+'-qualified',key,'original') if not stage else Path(stem+'-probe-objects',key)
    meta=read(where/'entry.metadata.json')
    obj=where/'entry.o'
    [prefix]=meta['segmented_prefix_runs']
    [h]=meta['indexed_histogram_runs']
    width=prefix['segment_width']
    assert h['last']==prefix['last'] and h['last']%width==0 and h['rows_per_group']==4
    assert h['bucket_stride']*h['rows_per_group']==h['last']
    mec=Path('cases',key,'main.mec').read_text()
    assert 'counts, shift, 2u64)' in mec and 'shift + 2u64' in mec and 'shift >= 32u64' in mec
    assert f"* {h['bucket_stride']}u64 + (i - 1u64) / 4u64 + 2u64" in mec
    assert 'counts := [0u64' in mec
    # Each group's four keys can increase one counter at most four times.
    # The unsigned union of counters from 0 through 4 fits three bits.
    assert 7<=(2**64-1)//width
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
