"""Verify the reached grouped and replay loops in the linked MD Grid machines."""
from collections import Counter, deque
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
sizes = ('stock', 'large')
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
    division = max(pc for pc,(op,_) in asm.items() if op=='fdiv.2d')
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
    assert sum(asm[pc][0]=='ldr' and asm[pc][1].startswith('q') for pc in seen)==3
    return dict(start=head, backedge=tail, offsets=seen, instructions=len(seen), ops=dict(counts),
                stack_operands=sum('[sp' in asm[pc][1] for pc in seen),
                branches=sum(op.startswith(('cb','tb','b.')) or op=='b' for op,_ in (asm[i] for i in seen)),
                input_broadcasts=counts['dup.2d'], address_shifts=counts['lsl'])


def batch(asm, base):
    tests = [pc for pc,(op,_) in asm.items() if op=='fcmeq.2d']
    divisions = [pc for pc,(op,_) in asm.items() if op=='fdiv.2d']
    assert len(tests)==len(divisions)==5 and tests[3]<divisions[0]<divisions[3]<tests[4]
    gate = next(i for i in range(tests[3],divisions[0],4) if asm[i][0] in ('cbz','cbnz'))
    back = next(i for i in range(divisions[3]+4,tests[4],4)
                if asm[i][0]=='b' and jump(asm[i][1],base)<tests[0])
    head = jump(asm[back][1],base)

    # Follow the path containing the packed predicates and the four ordered
    # divisions. The true branch of the predicate avoids all replay code.
    checkpoints = [*tests[:4],gate,*divisions[:4],back]
    queue = deque([(head,0,[])])
    seen = set()
    while queue:
        pc, reached, path = queue.popleft()
        state = pc,reached
        if state in seen or not head <= pc <= back or pc not in asm:
            continue
        seen.add(state)
        if pc in checkpoints:
            if pc != checkpoints[reached]:
                continue
            reached += 1
        path = [*path,pc]
        if reached==len(checkpoints):
            break
        op, operands = asm[pc]
        if op in ('ret','br','blr','bl'):
            continue
        if op=='b' or op.startswith(('b.','cb','tb')):
            queue.append((jump(operands,base),reached,path))
        if op!='b':
            queue.append((pc+4,reached,path))
    else:
        raise AssertionError('No continuing approved batch')

    counts = Counter(asm[i][0] for i in path)
    assert counts['fcmeq.2d']==4 and counts['orr.16b']==3
    assert counts['mov.d']==counts['umaxp.4s']==1 and counts['fdiv.2d']==4
    assert sum(asm[pc][0]=='ldr' and asm[pc][1].startswith('q') and '[sp' not in asm[pc][1] for pc in path)==12
    assert not any(op.startswith(('fmla','fms','fmadd')) for op in counts)
    return dict(start=head, backedge=back, gate=gate, pairs=4, ops=dict(counts), offsets=path,
                instructions=len(path), stack_operands=sum('[sp' in asm[pc][1] for pc in path),
                branches=sum(op=='b' or op.startswith(('b.','cb','tb')) for op,_ in (asm[i] for i in path)))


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
    grouped=batch(parsed,base) if role=='B' else None
    packed_span_bytes=proof.get('packed_neighbor_span_bytes')
    assert capacity==27 and packed_span_bytes==6496
    report.update(object_sha256=digest(obj),code_bytes=meta['code_bytes'],
                  stack_bytes=meta['stack_bytes'], capacity=capacity, packed_span_bytes=packed_span_bytes, batch=grouped, match={})
    if timed:
        for lane in ('whole','entry'):
            actors=[('primary',primary['actors'][lane][key][role])]
            actors.extend((p,controls[size]['actors'][lane+'/'+p][role]) for p in ('2e00','2e80'))
            for placement, actor in actors:
                binary=Path(actor['path'],actor['binary'])
                assert digest(binary)==actor['binary_sha256'] and digest(binary.parent/'entry.o')==report['object_sha256']
                entry,body,ops=capture(binary,symbol,evidence/(role+'-'+lane+'-'+placement+'.asm'))
                offsets=report['offsets']+([] if grouped is None else grouped['offsets'])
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
    assert all(a['match'][lane]['entry']==b['match'][lane]['entry'] for lane in a['match'])
    model=read(Path('subdomain-neighbor-spans-batch-census.json'))[size]
    reports['md-grid/'+size]=dict(before=a,after=b,model=model)
    group=b['batch']
    print(size,'base/replay pair instructions',a['instructions'],b['instructions'],
          'batch instructions',group['instructions'],'batch stack operands',group['stack_operands'],
          'guard transfers',model['single_pair_guards'],model['batched_guards']+model['fallback_pair_guards'],flush=True)
write(Path(trial+'-proof/results.json'),reports)
