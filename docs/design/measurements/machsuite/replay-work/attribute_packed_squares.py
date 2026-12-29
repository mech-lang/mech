"""Trace the admitted dense weight update in each object. Check that both timed links
and the independent sample link contain the same instructions at these offsets."""
from pathlib import Path
import re, sys, subprocess
from collections import Counter
from recover_workers import digest,read,write
from profile_radix_hot_paths import OBJDUMP
from attribute_window import decode
from inspect_affine_tiles import windows,branch
p,s=sys.argv[1:3]
post='--profile' in sys.argv
if post:plan=read(Path(s+'-matched/plan.json'))
def dis(path,to):
    body=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',path],text=True)
    to.write_text(body)
    raw=re.findall(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+',body)
    return int(raw[0][0],16),[v for _,v in raw],decode(body)
def inspect(key,label):
    a=label=='A'
    src=Path(p+'-qualified',key,'original') if a else Path(s+'-probe-objects',key)
    target=Path(s+'-proof',key)
    target.mkdir(parents=True,exist_ok=True)
    base,words,ops=dis(src/'entry.o',target/(label+'-obj.asm'))
    meta=read(src/'entry.metadata.json')
    assert digest(src/'entry.o')==meta['object_sha256']
    assert len(meta['map_square_folds'])==3
    if a:
        # On the prior object a continuing pair takes a split backedge.
        # The taken path checks remaining width and both packed strides.
        [at]=[i for i,(op,srcs) in ops.items() if op=='fsub.2d' and any('lsl #9' in ops[q][1] for q in range(i-40,i,4))
            and any(ops[q][0]=='fadd' for q in range(i,i+64,4))]
        latch=next(i for i in range(at,at+80,4) if ops[i][0]=='b')
        head=branch(ops[latch][1],base)
        assert ops[head][0]=='cmp' and ops[head+4][0]=='b.lo'
        mid=branch(ops[head+4][1],base)
        to=next(i for i in range(mid,mid+40,4) if ops[i][0]=='b.eq')
        begin=branch(ops[to][1],base)
        pc=[head,head+4]+list(range(mid,to+4,4))+list(range(begin,latch+4,4))
        width=2
    else:
        [(head,latch,pc,_)]=[(lo,hi,on,h) for lo,hi,on,h in windows(base,ops)
            if h['fadd']==4 and h['b.lo']==1 and h['ldp']==2 and h['stp']==1 and h['fsub.2d']==2
            and any('lsl #9' in ops[q][1] for q in range(lo-100,lo,4))]
        width=4
    assert len(set(pc))==len(pc)
    hist=Counter(ops[i][0] for i in pc)
    stack=sum('[sp' in ops[i][1] for i in pc)
    assert hist['fadd']==width and hist['fmul.2d']==width*3//2 and hist['fsub.2d']==width//2
    assert hist['and.16b']==hist['cmeq.2d']==hist['orr.16b']==width//2
    assert hist['ccmp']==(2 if a else 0)
    assert not any(op.startswith(('fmadd','fmla','fmsub','fmls')) for op in hist)
    assert stack==2
    assert len([i for i in pc if ops[i][0] in ('ldr','ldp') and ops[i][1].startswith('q') and '[sp' not in ops[i][1]])==2
    assert len([i for i in pc if ops[i][0] in ('str','stp') and ops[i][1].startswith('q') and '[sp' not in ops[i][1]])==1
    assert sum(ops[i][0].startswith('b') for i in pc)==(3 if a else 1)
    fixtures=read(Path('cases',key,'typed-inputs.json'))
    source=Path('cases',key,'main.mec').read_text()
    assert 'w2[r,c] - (a1[r] * d2[c]) * 0.01' in source
    rows,cols=fixtures['second-weights']['shape']
    assert cols==rows==64 and cols%width==0
    steps=fixtures['examples']['shape'][0]
    count=rows*cols//width
    result=dict(object=meta['object_sha256'],width=width,body=pc,operations=dict(hist),examples=steps,
        body_bytes=meta['code_bytes'],frame=meta['stack_bytes'],per_example=dict(passes=count,instructions=len(pc)*count,
        updates=count*width,spills=stack*count,checks=count*hist['ccmp'],branches=count*(3 if a else 1),additions=count*hist['fadd']))
    if post:
        out={}
        def check(file,boundary):
            origin,body,_=dis(file,target/(label+'-'+boundary+'.asm'))
            assert all(body[i//4]==words[i//4] for i in pc)
            out[boundary]=origin
        for lane in ['entry','whole']:
            actor=plan['actors'][lane][key][label]
            exe=Path(actor['path'])/actor['binary']
            assert digest(exe)==actor['binary_sha256'] and digest(exe.parent/'entry.o')==result['object']
            check(exe,lane)
        sample=Path(s+'-profile',key.split('/')[1],label)
        assert digest(sample/'entry.o')==result['object']
        check(sample/'mech-entry','profile')
        assert out['entry']==out['profile']
        result['addresses']=out
        result['samples']=[]
        for interval in (173,277):
            h=Counter()
            for line in (sample/f'samples-{interval}.txt').read_text().splitlines():
                if line.startswith('1 '):
                    _,n,offset,*_=line.split()
                    h[int(offset)]+=int(n)
            reached=sum(h[i] for i in pc)
            assert reached>0
            result['samples'].append(dict(steady=reached,total=sum(h.values()),percent=round(reached*100/sum(h.values()),2)))
    return result
results={}
for size in ['small','stock','large']:
    k='backprop/'+size
    before,after=[inspect(k,side) for side in 'AB']
    if post:assert before['addresses']==after['addresses']
    print(k,before['per_example'],after['per_example'],flush=True)
    if post:print(k,[[x['percent'] for x in record['samples']] for record in (before,after)],flush=True)
    results[k]=dict(before=before,after=after)
write(Path(s+'-work.json'),results)
