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
def bodies(t,width,grouped):
    m=decode(t)
    raw=re.findall(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+',t)
    begin=int(raw[0][0],16)
    words={int(a,16)-begin:w for a,w in raw}
    found=[]
    for lo,hi,ops in loops(m):
        if hi-lo>512 or ops['csel']!=0 or ops['lsr']!=width+1:continue
        # For valid signed conversions take GE. For non-overflowing counts take NE.
        # For scatter, LO commits in-range positions. The final LO repeats the loop.
        # HS and LT correspond to exits on this continuing path.
        pc=lo
        hot=[]
        while True:
            assert lo<=pc<=hi and pc not in hot,(hex(pc),hex(lo),hex(hi),ops)
            hot.append(pc)
            op,args=m[pc]
            if op=='cbz' or op=='tbz':
                pc+=4
            elif op in ('cbnz','tbnz'):
                pc=int(args.split(',')[-1].split()[0],16)-begin
            elif op in ('b.lo','b.ne','b.ge','b'):
                pc=int(args.split()[0],16)-begin
            else:
                assert op not in ('bl','blr','ret') and (not op.startswith('b.') or op in ('b.hs','b.lt','b.eq')),op
                pc+=4
            if pc==lo:break
        success=[m[at] for at in hot]
        counts=Counter(op for op,args in success)
        stack=sum('[sp' in a for op,a in success)
        reads=sum((1 if op in ('ldr','ldur') else 2 if op=='ldp' else 0) for op,a in success if '[sp' not in a)
        writes=sum(op in ('str','stur') and '[sp' not in a for op,a in success)
        assert reads==width*2 and writes in [width,width*2] and counts['csel']==0,(reads,writes,counts)
        assert sum(op=='lsr' and '#2' in arg for op,arg in success)==1
        assert counts['cmp']+counts['ccmp']==(width+1 if grouped and writes==width else width*2+1),counts
        name='counts' if writes==width else 'scatter'
        found.append((name,dict(lo=lo,hi=hi,hot=hot,ops=dict(counts),instructions=len(hot),width=width,stack=stack,
            reads=reads,writes=writes,branches=sum(op.startswith('b.') or op in ('cbz','cbnz','tbz','tbnz') for op,a in success),bytes=''.join(words[i] for i in range(lo,hi+4,4)))))
    assert len(found)==2 and len(dict(found))==2,found
    return dict(found)

def dump(src,out,width,grouped):
    asm=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',src],text=True,stderr=subprocess.PIPE)
    out.write_text(asm)
    return bodies(asm,width,grouped)

def inspect(key,stage):
    name=[prev,stem][stage]
    role='AB'[stage]
    width=4
    size=key.split('/')[1]
    dest=Path(stem+'-proof',key)
    dest.mkdir(parents=True,exist_ok=True)
    where=Path(prev+'-qualified',key,'original') if not stage else Path(stem+'-probe-objects',key)
    meta=read(where/'entry.metadata.json')
    obj=where/'entry.o'
    hot=dump(obj,dest/(role+'-object.asm'),width,stage)
    [h]=meta['indexed_histogram_runs']
    [s]=meta['stable_scatter_runs']
    assert h['last']==s['last'] and h['rows_per_group']==s['rows_per_group']==4 and h['last']%4==0
    record=dict(loops=hot,items=h['last'],passes=16,sha=digest(obj),entry_bytes=meta['code_bytes'],stack_bytes=meta['stack_bytes'])
    assert record['sha']==meta['object_sha256']
    if post:
        path=Path((name if stage else 'packed-offsets')+'-radix-profile',size)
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
                if kind!='1':continue
                hits[int(pc)]+=int(n)
            samples={k:sum(hits[i] for i in v['hot']) for k,v in hot.items()}
            assert min(samples.values())>0
            shares.append(dict(total=sum(hits.values()),period=period,**samples))
        record['samples']=shares
    return record
results={}
for key,entry in probe.items():
    if not entry['changed']:continue
    a,b=[inspect(key,i) for i in [0,1]]
    assert a['items']==b['items']
    for kind in ('counts','scatter'):
        x,y=[v['loops'][kind] for v in [a,b]]
        assert x['branches']==y['branches']
        assert x['reads']==y['reads'] and x['writes']==y['writes']
        if kind=='counts':
            assert x['instructions']-x['stack']-y['instructions']+y['stack']==2*x['width'],(x['ops'],y['ops'])
            assert x['ops']['add']==y['ops']['add'] and x['ops']['cmp']==y['ops']['cmp']+x['width']
            assert x['ops']['mov']==y['ops']['mov']+x['width']
            assert y['ops'].get('cbz',0)+y['ops'].get('cbnz',0)==x['width']
        else:
            assert x['instructions']-x['stack']==y['instructions']-y['stack']
            for op in ('cmp','b.lo','lsr','lsl','add','and'):assert x['ops'].get(op)==y['ops'].get(op)
        print(key,kind,'instructions per four',x['instructions'],y['instructions'],'stack per four',x['stack'],y['stack'],'conditional branches',x['branches'],y['branches'])
    print('items per pass',a['items'],'passes',a['passes'])
    if post:
        print('sampled %',[[round(100*(s['counts']+s['scatter'])/s['total'],1) for s in v['samples']] for v in (a,b)])
    results[key]=dict(before=a,after=b)
write(Path(stem+'-work.json'),results)
