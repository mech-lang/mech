"""Locate the changed pair loops and verify their instructions against each measured and sampled worker."""
from profile_radix_hot_paths import OBJDUMP
from attribute_window import decode
from pathlib import Path
from recover_workers import read,write,digest
from collections import Counter
import subprocess,re,sys

prev,stem=sys.argv[1:3]
post='--profile' in sys.argv
plan=read(Path(stem+'-matched/plan.json')) if post else None
probe=read(Path(stem+'-probe-objects/results.json'))
assert len(probe)==30 and all(k.startswith('backprop/')==v['changed'] for k,v in probe.items())
def counters(txt):
    a=decode(txt)
    words=[w for w in re.findall(r'(?m)^[ \t]*[0-9a-f]+:[ \t]+([0-9a-f]{8})[ \t]+',txt)]
    assert len(words)==len(a)
    pairs=[]
    for pc,(op,s) in a.items():
        if op not in ('b','b.lo','b.lt'):continue
        m=re.search(r'\+0x([0-9a-f]+)>',s)
        if m is None:continue
        lo=int(m[1],16)
        if lo>=pc or pc-lo>520:continue
        ops=Counter(a[i][0] for i in range(lo,pc+4,4))
        if ops['fsub.2d']==2 and ops['fmul.2d']==4 and not ops['udiv'] and not ops['umulh']:
            pairs.append(dict(first=lo,last=pc,packed_subtracts=ops['fsub.2d'],packed_multiplies=ops['fmul.2d'],instructions=''.join(words[lo//4:pc//4+1])))
    return pairs
def calculate(path,save):
    asm=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',path],text=True,stderr=subprocess.PIPE)
    save.write_text(asm)
    return counters(asm)
def inspect(key,i):
    label='AB'[i]
    folder=Path(stem+'-proof',key)
    folder.mkdir(parents=True,exist_ok=True)
    d=Path(stem+'-probe-objects',key) if i else Path(prev+'-qualified',key,'original')
    meta=read(d/'entry.metadata.json')
    h=digest(d/'entry.o')
    assert h==meta['object_sha256']
    pairs=calculate(d/'entry.o',folder/(label+'-object.asm'))
    print(key,label,'two-row packed loops',len(pairs),[hex(l['first']) for l in pairs])
    assert len(pairs)==[1,3][i]
    row=dict(sha=h,code=meta['code_bytes'],frame=meta['stack_bytes'],loops=pairs)
    if post:
        for lane in ['whole','entry']:
            actor=plan['actors'][lane][key][label]
            here=Path(actor['path'])
            assert digest(here/'entry.o')==h and digest(here/actor['binary'])==actor['binary_sha256']
            assert calculate(here/actor['binary'],folder/(label+'-'+lane+'.asm'))==pairs
        prof=Path(stem+'-profile',key.split('/')[1],label)
        if prof.is_dir():
            assert digest(prof/'entry.o')==h and counters((prof/'root.asm').read_text())==pairs
            row['samples']=[]
            for period in [173,277]:
                hits=Counter()
                for line in (prof/f'samples-{period}.txt').read_text().splitlines():
                    if line.startswith('1 '):
                        _,n,addr,*_=line.split()
                        hits[int(addr)]+=int(n)
                detail=[sum(hits[j] for j in range(l['first'],l['last']+4,4)) for l in pairs]
                row['samples'].append(dict(period=period,total=sum(hits.values()),paired=detail))
            print(key,label,'samples',row['samples'])
    return row
summaries={}
for key,p in probe.items():
    if not p['changed']:continue
    summaries[key]=dict(before=inspect(key,0),after=inspect(key,1))
write(Path(stem+'-work.json'),summaries)
