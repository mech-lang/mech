"""Verify the actual packed divisions in re-linked workers and the matched profile."""
from profile_radix_hot_paths import OBJDUMP
from recover_workers import read,write,digest
from attribute_window import decode
from collections import Counter
from pathlib import Path
import re,subprocess,sys

base,stem=sys.argv[1:3]
post='--profile' in sys.argv
observed=read(Path(stem+'-probe-objects/results.json'))
assert len(observed)==30 and all(v['changed']==k.startswith('backprop/') for k,v in observed.items())
plan=read(Path(stem+'-matched/plan.json')) if post else None
def loops(text):
    asm=decode(text)
    matches=re.findall(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+',text)
    origin=int(matches[0][0],16)
    words={int(pc,16)-origin:word for pc,word in matches}
    result=[]
    for hi,(op,arg) in asm.items():
        if op!='b' and not op.startswith('b.'):continue
        if not arg.startswith('0x'):continue
        lo=int(arg.split()[0],16)-origin
        if not 0<hi-lo<=200:continue
        full=[asm[pc] for pc in range(lo,hi+4,4)]
        if sum(op=='fdiv.2d' for op,arg in full)!=1:continue
        if any(x['start']>=lo and x['end']<=hi for x in result):continue
        result.append(dict(start=lo,end=hi,words=''.join(words[pc] for pc in range(lo,hi+4,4)),
                           stack=sum('[sp' in a for op,a in full)))

    return dict(loops=result,vector_ops=sum(op=='fdiv.2d' for op,_ in asm.values()),
                bytes=len(matches)*4)

def dump(p,out,symbol='mech_compact_closed_v2'):
    text=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_'+symbol,p],text=True,stderr=subprocess.PIPE)
    out.write_text(text)
    return loops(text)
def inspect(case,i):
    label='AB'[i]
    target=Path(stem+'-proof',case)
    target.mkdir(parents=True,exist_ok=True)
    d=Path(stem+'-probe-objects',case) if i else Path(base+'-qualified',case,'original')
    m=read(d/'entry.metadata.json')
    h=digest(d/'entry.o')
    assert h==m['object_sha256']
    body=dump(d/'entry.o',target/(label+'-object.asm'))
    entry=dict(sha=h,frame=m['stack_bytes'],machine=body)
    symbol='mech_compact_divide_by_scalar'
    if i:
        helper=dump(d/'entry.o',target/'leaf.asm',symbol)
        entry['helper']=helper
        assert 'fsqrt' not in (target/'leaf.asm').read_text()
        assert helper['vector_ops']==1 and len(helper['loops'])==1
        # Branch over the odd tail and epilogue when at least two cells remain.
        asm=decode((target/'leaf.asm').read_text())
        q=helper['loops'][0]
        pc=q['start']
        executed=[]
        while True:
            assert pc not in executed and q['start']<=pc<=q['end']
            executed.append(pc)
            op,arg=asm[pc]
            if pc==q['end']:
                assert op=='b'
                break
            if op=='b.hs':
                pc=int(re.search(r'\+0x([0-9a-f]+)>',arg)[1],16)
            else: pc+=4
        assert not any('[sp' in asm[x][1] for x in executed)
        assert Counter(asm[x][0] for x in executed)['fdiv.2d']==1
        entry['continuing_pair']=executed
        assert (target/'B-object.asm').read_text().count('fsqrt')==6
        assert not body['vector_ops']
    else:
        assert body['vector_ops']==14 and len(body['loops'])==14
    if post:
        for lane in ['entry','whole']:
            actor=plan['actors'][lane][case][label]
            here=Path(actor['path'])
            exe=here/actor['binary']
            assert digest(here/'entry.o')==h and digest(exe)==actor['binary_sha256']
            assert dump(exe,target/(label+'-'+lane+'.asm'))==body
            if i:
                assert dump(exe,target/(label+'-'+lane+'-leaf.asm'),symbol)==helper
        sample=Path(stem+'-profile',case.split('/')[1],label)
        if sample.is_dir():
            assert digest(sample/'entry.o')==h
            assert loops((sample/'root.asm').read_text())==body
            record=[]
            chosen={pc for q in body['loops'] for pc in range(q['start'],q['end']+4,4)}
            if i:
                from attribute_score_row import instructions as parse
                orig,_=parse(sample/'root.asm')
                leaf,_=parse(sample/'division.asm')
                assert loops((sample/'division.asm').read_text())==helper
                chosen=set(range(leaf-orig,leaf-orig+helper['bytes'],4))
            for period in (173,277):
                hits=Counter()
                for line in (sample/f'samples-{period}.txt').read_text().splitlines():
                    if line.startswith('1 '):
                        _,n,offset,*_=line.split()
                        hits[int(offset)]+=int(n)
                n=sum(hits[pc] for pc in chosen)
                assert n>0
                record.append(dict(division_loops=n,total=sum(hits.values()),period=period))
            entry['samples']=record
            print(case,label,'sampled %',[round(100*r['division_loops']/r['total'],2) for r in record])
    return entry
results={}
for key,meta in observed.items():
    if not meta['changed']:continue
    a,b=(inspect(key,i) for i in [0,1])
    for spec in (a,b):
        machine=spec['machine']
        print(key,spec['frame'],machine['bytes'],len(machine['loops']),machine['vector_ops'])
    print('division helper',b['helper']['bytes'],'bytes')
    assert b['machine']['bytes']+b['helper']['bytes']<a['machine']['bytes']
    assert b['machine']['vector_ops']<a['machine']['vector_ops']
    results[key]=dict(before=a,after=b)
write(Path(stem+'-work.json'),results)
