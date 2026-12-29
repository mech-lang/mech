"""Attribute continuing packed range visits in the linked MD Grid machines."""
from collections import Counter
from itertools import product
from math import isfinite
from pathlib import Path
import re
import subprocess
import sys

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write


parent, trial = sys.argv[1:3]
timed = '--timed' in sys.argv
sizes = ('small', 'stock', 'large')
cases = {'md-grid/' + size for size in sizes}
preflight = read(Path(trial + '-probe-objects/results.json'))
assert len(preflight)==30 and {key for key,value in preflight.items() if value['changed']}==cases
if timed:
    primary = read(Path(trial + '-matched/plan.json'))
    controls = {size: read(Path(trial+'-placement-'+size, 'plan.json')) for size in sizes}


def capture(path, symbol, label):
    code = subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols='+symbol,path],text=True)
    label.write_text(code)
    words = re.findall(r'(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+', code)
    return int(words[0][0],16), [word for _,word in words], decode(code)


def jump(operands, base):
    return int(operands.split('<',1)[0].strip().rsplit(' ', 1)[-1],16)-base


def continuing(asm, base):
    [division] = [pc for pc,(op,_) in asm.items() if op=='fdiv.2d']
    head, tail, _ = next((head,tail,n) for head,tail,n in loops(asm) if head < division < tail)
    [test] = [pc for pc in range(head,division,4) if asm[pc][0]=='fcmeq.2d']
    guard = next(pc for pc in range(test+4,division,4) if asm[pc][0] in ('cbnz','cbz'))
    pc = head
    seen = []
    while True:
        assert pc in asm and pc not in seen and head<=pc<=tail
        seen.append(pc)
        op, operands = asm[pc]
        if pc==tail:
            assert jump(operands,base)==head
            break
        if op=='b' or pc==guard and op=='cbz':
            pc=jump(operands,base)
        else:
            assert pc==guard or not op.startswith(('b.','cb','tb'))
            pc+=4
    assert division in seen
    counts=Counter(asm[pc][0] for pc in seen)
    assert not any(op.startswith(('fmla','fms','fmadd')) for op in counts)
    assert counts['ldr']==3 and all(asm[pc][1].startswith('q') for pc in seen if asm[pc][0]=='ldr')
    return dict(start=head, backedge=tail, offsets=seen, instructions=len(seen), ops=dict(counts),
                stack_operands=sum('[sp' in asm[pc][1] for pc in seen),
                branches=sum(op.startswith(('cb','tb','b.')) or op=='b' for op,_ in (asm[i] for i in seen)),
                input_broadcasts=counts['dup.2d'], address_shifts=counts['lsl'])


def census(size, resume):
    fields=read(Path('cases','md-grid',size,'typed-fixture.json'))['inputs']
    counts=fields['counts']['values']
    width=round(len(counts)**(1/3))
    xyz=list(zip(*(fields[axis]['values'] for axis in ('xs','ys','zs')),strict=True))
    stride=len(xyz)//len(counts)
    assert all(all(map(isfinite,cells)) for cells in xyz)
    assert len(xyz)==len(counts)*stride and width**3==len(counts) and max(counts)<=stride
    grid={p:range(i*stride,i*stride+counts[i]) for i,p in enumerate(product(range(width),repeat=3))}
    pairs=scalar=updates=skips=miss=nonempty=0
    for center,points in grid.items():
        neighbors=list(product(*(range(max(0,x-1),min(width,x+2)) for x in center)))
        for point in points:
            for loc in neighbors:
                span=grid[loc]
                nonempty+=bool(span)
                current=span.start
                while current<span.stop:
                    pair=current+1<span.stop
                    if pair and all(xyz[point][0]!=xyz[q][0] for q in (current,current+1)):
                        pairs+=1
                        current+=2
                    else:
                        miss+=pair
                        stop=current+1 if resume else span.stop
                        for q in range(current,stop):
                            scalar+=1
                            updates+=xyz[q]!=xyz[point]
                            skips+=xyz[q]==xyz[point]
                        current=stop
    assert updates+skips==scalar
    return dict(paired_iterations=pairs, scalar_members=scalar, scalar_updates=updates, identity_members=skips,
                unsuccessful_pair_admissions=miss, nonempty_ranges=nonempty,
                active_updates=2*pairs+updates, all_members=2*pairs+scalar)


def inspect(stem, size, role, evidence):
    key='md-grid/'+size
    directory=Path(stem+'-probe-objects',key) if role=='B' else Path(stem+'-qualified',key,'original')
    obj=directory/'entry.o'
    meta=read(directory/'entry.metadata.json')
    assert meta['object_sha256']==digest(obj)
    [proof]=meta['ordered_float_range_folds']
    assert proof['clipped_rank']==3 and proof['outer_trip_limit']==27
    symbol='_mech_compact_closed_v2'
    base,words,parsed=capture(obj,symbol,evidence/(role+'-object.asm'))
    report=continuing(parsed,base)
    report.update(object_sha256=digest(obj),code_bytes=meta['code_bytes'],
                  stack_bytes=meta['stack_bytes'], visits=census(size,role=='B'), match={})
    assert report['stack_operands']==0
    if timed:
        for lane in ('whole','entry'):
            actors=[('primary',primary['actors'][lane][key][role])]
            actors.extend((p,controls[size]['actors'][lane+'/'+p][role]) for p in ('2e00','2e80'))
            for placement, actor in actors:
                binary=Path(actor['path'],actor['binary'])
                assert digest(binary)==actor['binary_sha256'] and digest(binary.parent/'entry.o')==report['object_sha256']
                entry,body,ops=capture(binary,symbol,evidence/(role+'-'+lane+'-'+placement+'.asm'))
                offsets=report['offsets']
                assert [body[i//4] for i in offsets]==[words[i//4] for i in offsets]
                report['match'][lane+'/'+placement]=dict(entry=entry, loop=entry+report['start'])
    return report


reports={}
for size in sizes:
    evidence=Path(trial+'-proof','md-grid',size)
    evidence.mkdir(parents=True,exist_ok=True)
    a=inspect(parent,size,'A',evidence)
    b=inspect(trial,size,'B',evidence)
    op_a,op_b=(Counter(row['ops']) for row in (a,b))
    assert op_a['fadd']==6 and op_b['fadd']==2 and op_b['fadd.2d']==op_a['fadd.2d']+2
    assert op_a['fdiv.2d']==op_b['fdiv.2d']==1 and op_a['fmul.2d']==op_b['fmul.2d']
    assert a['visits']['active_updates']==b['visits']['active_updates']
    assert a['visits']['all_members']==b['visits']['all_members']
    assert a['visits']['nonempty_ranges']==b['visits']['nonempty_ranges']
    assert a['visits']['scalar_members']>b['visits']['scalar_members']
    assert all(a['match'][lane]['entry']==b['match'][lane]['entry'] for lane in a['match'])
    assert digest(Path('scaled-axes-md-profile',size,'entry.o'))==a['object_sha256']
    reports['md-grid/'+size]=dict(before=a,after=b)
    print(size,'paired instructions', a['instructions'],b['instructions'],
          'broadcasts',a['input_broadcasts'],b['input_broadcasts'],
          'address shifts',a['address_shifts'],b['address_shifts'],
          'paired visits', a['visits']['paired_iterations'],b['visits']['paired_iterations'],
          'scalar members',a['visits']['scalar_members'],b['visits']['scalar_members'],flush=True)
write(Path(trial+'-proof/results.json'),reports)
