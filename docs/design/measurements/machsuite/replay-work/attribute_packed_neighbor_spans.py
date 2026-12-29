"""Verify stream packing and ordered member arithmetic in the linked MD Grid machines."""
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
    pairs=scalar=updates=skips=miss=nonempty=coordinates=builds=records=scheduled=0
    for center,points in grid.items():
        neighbors=list(product(*(range(max(0,x-1),min(width,x+2)) for x in center)))
        if points:
            builds+=1
            scheduled+=len(neighbors)
            records+=sum(bool(grid[loc]) for loc in neighbors)
        for point in points:
            coordinates+=len(neighbors)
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
                active_updates=2*pairs+updates, all_members=2*pairs+scalar, schedule_builds=builds,
                schedule_hits=sum(counts)-builds, coordinate_visits=coordinates,
                scheduled_coordinates=scheduled, schedule_records=records)



def scheduled(asm,base):
    # The two words are consumed by an ordered walk whose backedge advances
    # the record pointer by exactly 16. The continuing numeric pair is inside.
    [division]=[pc for pc,(op,_) in asm.items() if op=='fdiv.2d']
    readers=[]
    for head,tail,_ in loops(asm):
        if not head < division < tail:
            continue
        first=re.fullmatch(r'x\d+, \[(x\d+)\]',asm[head][1])
        second=re.fullmatch(r'x\d+, \[(x\d+), #0x8\]',asm[head+4][1])
        if (asm[head][0],asm[head+4][0])!=('ldr','ldr') or not first or not second or first[1]!=second[1]:
            continue
        if not any(asm[pc]==('add',f'{first[1]}, {first[1]}, #0x10') for pc in range(division,tail,4)):
            continue
        readers.append((head,tail))
    [(reader,tail)] = readers

    writes=[]
    for head,backedge,ops in loops(asm):
        if backedge>=reader or backedge-head>360 or ops['str']!=2 or ops['fdiv.2d']:
            continue
        if not any(asm[pc][0]=='ldr' and re.fullmatch(r'x\d+, \[x\d+, x\d+, lsl #3\]',asm[pc][1])
                   for pc in range(head,backedge,4)):
            continue
        stores=[pc for pc in range(head,backedge,4) if asm[pc][0]=='str']
        pairs=[re.fullmatch(r'x\d+, \[x\d+, (x\d+)\]',asm[pc][1]) for pc in stores]
        if all(pairs) and pairs[0][1]==pairs[1][1]:
            writes.append((head,backedge,stores))
    assert writes
    producer,backedge,stores=min(writes,key=lambda item:item[1]-item[0])
    hits=[pc for pc,(op,arg) in asm.items() if op=='b' and pc<producer and backedge<jump(arg,base)<reader
          and any(asm[q][0]=='ccmp' for q in range(pc-32,pc,4) if q in asm)]
    assert len(hits)==1, (hex(producer),hex(backedge),hex(reader),hits)
    return dict(build_at=producer, count_read_at=next(pc for pc in range(producer,backedge,4)
                if asm[pc][0]=='ldr' and 'lsl #3' in asm[pc][1]), stores=stores, hit_jump=hits[0],
                reads=[reader,reader+4], schedule_backedge=tail,
                checked_offsets=sorted(set([*stores,hits[0],*range(reader,reader+8,4),tail,
                                             *range(producer,backedge+4,4)])))



def pack_copy(asm,base):
    copy=[]
    for start,tail,ops in loops(asm):
        if ops['str']!=3 or ops['ldr']!=3 or ops['add']!=1 or ops['cmp']!=1 or sum(ops.values())!=9:
            continue
        stores=[pc for pc in range(start,tail,4) if asm[pc][0]=='str']
        values=[re.fullmatch(r'q\d+, \[x\d+, (x\d+)\]',asm[i][1]) for i in stores]
        if not all(values) or len({value[1] for value in values})!=1:
            continue
        cursor=values[0][1]
        if ('add',f'{cursor}, {cursor}, #0x10') not in [asm[pc] for pc in range(start,tail,4)]:
            continue
        assert jump(asm[tail][1],base)==start
        [bound]=[i for i in range(start-176,start,4) if asm.get(i,('', ''))[0]=='cmp' and asm[i][1].endswith(', #0x870')]
        copy.append(dict(start=start, tail=tail, stores=stores, capacity_guard=bound,
                         checked_offsets=list(range(start,tail+4,4))+[bound,bound+4]))
    [match]=copy
    return match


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
    capacity=proof.get('ordered_range_schedule_capacity')
    schedule=scheduled(parsed,base) if role=='A' else None
    copy=pack_copy(parsed,base) if role=='B' else None
    packed_span_bytes=proof.get('packed_neighbor_span_bytes')
    assert capacity==27 and packed_span_bytes==(6496 if role=='B' else None)
    report.update(object_sha256=digest(obj),code_bytes=meta['code_bytes'],
                  stack_bytes=meta['stack_bytes'], capacity=capacity, packed_span_bytes=packed_span_bytes, visits=census(size,True), schedule=schedule, copy=copy, match={})
    assert report['stack_operands']==0
    if timed:
        for lane in ('whole','entry'):
            actors=[('primary',primary['actors'][lane][key][role])]
            actors.extend((p,controls[size]['actors'][lane+'/'+p][role]) for p in ('2e00','2e80'))
            for placement, actor in actors:
                binary=Path(actor['path'],actor['binary'])
                assert digest(binary)==actor['binary_sha256'] and digest(binary.parent/'entry.o')==report['object_sha256']
                entry,body,ops=capture(binary,symbol,evidence/(role+'-'+lane+'-'+placement+'.asm'))
                offsets=report['offsets']+([] if schedule is None else schedule['checked_offsets'])+([] if copy is None else copy['checked_offsets'])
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
    assert op_a['fadd']==op_b['fadd']==2 and op_a['fadd.2d']==op_b['fadd.2d']
    assert op_a['fdiv.2d']==op_b['fdiv.2d']==1 and op_a['fmul.2d']==op_b['fmul.2d']
    assert a['visits']==b['visits']
    assert all(a['match'][lane]['entry']==b['match'][lane]['entry'] for lane in a['match'])
    model=read(Path('clipped-range-schedule-neighbor-packing-census.json'))[size]
    assert model['baseline']['interactions']==a['visits']['all_members']
    assert model['baseline']['scalar']==a['visits']['scalar_members']
    reports['md-grid/'+size]=dict(before=a,after=b,model=model)
    print(size,'paired instructions',a['instructions'],b['instructions'],
          'copy writes',len(b['copy']['stores']), 'range visits',model['baseline']['reached_ranges'],
          model['when_at_least']['2']['reached_ranges'],flush=True)
write(Path(trial+'-proof/results.json'),reports)
