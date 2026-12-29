"""Check the loop where the private row recurrence writes both score and direction."""
from pathlib import Path
import re,subprocess,sys
from collections import Counter
from profile_radix_hot_paths import OBJDUMP
from recover_workers import read,write,digest
from attribute_window import decode,loops
prev,stem=sys.argv[1:3]
post='--profile' in sys.argv
plan=read(Path(stem+'-matched/plan.json')) if post else None
probe=read(Path(stem+'-probe-objects/results.json'))
assert [key.startswith('nw/')==v['changed'] for key,v in probe.items()]==[True]*30
samples=[prev,stem]
def carried_selects(asm,lo,hi):
    rows=[asm[i] for i in range(lo,hi+4,4)]
    [(store,args)]=[(idx,args) for idx,(op,args) in enumerate(rows) if op=='str']
    carry=args.split(',')[0]
    # The score register reaches the next iteration unmodified.
    assert not any(op in ['ldr','ldrb','sub','mov','add','csel','uxtb'] and a.split(',')[0].lstrip('wx')==carry[1:] for op,a in rows[store+1:])
    depth={carry[1:]:0}
    for op,args in rows[:store]:
        regs=re.findall(r'\b[wx](\d+)',args)
        if op in ('ldrb','ldr','mov','uxtb'):
            depth.pop(regs[0],None)
        elif op in ('add','sub','csel'):
            src=[depth[i] for i in regs[1:] if i in depth]
            if src:
                if op=='csel': assert args.endswith(', gt')
                depth[regs[0]]=max(src)+(op=='csel')
            else:
                depth.pop(regs[0],None)
        else:
            assert op in ('cmp','b.lt')
    return depth[carry[1:]]

def body(t):
    instructions=decode(t)
    raw=re.findall(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+',t)
    begin=int(raw[0][0],16)
    words={int(a,16)-begin:word for a,word in raw}
    cand=[(lo,hi,ops) for lo,hi,ops in loops(instructions) if hi-lo<240 and ops['strb']==ops['ldrb']==ops['str']==1 and ops['csel']>=3]
    assert len(cand)==1,cand
    lo,hi,ops=cand[0]
    return dict(carried_selects=carried_selects(instructions,lo,hi),lo=lo,hi=hi,counts=dict(ops),stack=sum('[sp' in instructions[i][1] for i in range(lo,hi+4,4)),instructions=sum(ops.values()),bytes=''.join(words[i] for i in range(lo,hi+4,4)))
def dump(source,out):
    asm=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',source],text=True,stderr=subprocess.PIPE)
    out.write_text(asm)
    return body(asm)
def inspect(name,stage):
    size=name.split('/')[1]
    dest=Path(stem+'-proof',name)
    dest.mkdir(parents=True,exist_ok=True)
    role='AB'[stage]
    where=Path(prev+'-qualified',name,'original') if not stage else Path(stem+'-probe-objects',name)
    obj=where/'entry.o'
    meta=read(where/'entry.metadata.json')
    record=dump(obj,dest/(role+'-object.asm'))
    [facts]=meta['score_row_runs']
    record.update(cells=(facts['rows']-1)*(facts['columns']-1),rows=facts['rows']-1,sha=digest(obj),entry_bytes=meta['code_bytes'],stack_bytes=meta['stack_bytes'])
    assert record['sha']==meta['object_sha256']
    if post:
        path=Path(samples[stage]+'-alignment-profile',size)
        assert digest(path/'entry.o')==record['sha']
        assert body((path/'mech-entry.asm').read_text())['bytes']==record['bytes']
        for lane in ['entry','whole']:
            actor=plan['actors'][lane][name][role]
            exe=Path(actor['path'])/actor['binary']
            assert digest(exe)==actor['binary_sha256'] and digest(exe.parent/'entry.o')==record['sha']
            assert dump(exe,dest/(role+'-'+lane+'.asm'))['bytes']==record['bytes']
        shares=[]
        for period in (173,277):
            total=observed=0
            for line in (path/f'mech-{period}.samples').read_text().splitlines():
                kind,num,pc,_,symbol=line.split(' ',4)
                if kind!='1':continue
                total+=int(num)
                if record['lo']<=int(pc)<=record['hi']:observed+=int(num)
            assert 0<observed<total
            shares.append(dict(hits=observed,total=total,fraction=observed/total))
        record['samples']=shares
    return record
results={}
for case,item in probe.items():
    if not item['changed']:continue
    a,b=[inspect(case,i) for i in [0,1]]
    print(case,[(r['instructions'],r['stack'],r['entry_bytes'],r['stack_bytes'],r['counts'].get('adds',0),r['counts'].get('cset',0)) for r in [a,b]],flush=True)
    if post:print([[round(f['fraction'],4) for f in r['samples']] for r in (a,b)])
    assert a['cells']==b['cells'] and a['counts'].get('adds',0)==a['counts'].get('cset',0)==0
    assert b['counts'].get('adds',0)==b['counts'].get('cset',0)==0
    assert (a['carried_selects'],b['carried_selects'])==(2,1)
    results[case]=dict(before=a,after=b)
write(Path(stem+'-proof/results.json'),results)
