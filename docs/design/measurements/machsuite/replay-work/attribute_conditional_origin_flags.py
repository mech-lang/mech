"""Verify the conditional floating guard and the surrounding paired member loop."""
from collections import Counter
from itertools import product
from pathlib import Path
import re
import subprocess
import sys

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

parent, trial = sys.argv[1:3]
timed = '--timed' in sys.argv[3:]
root = '_mech_compact_closed_v2'

def disassemble(path):
    return subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols='+root,path],text=True)

def words(text):
    raw = re.findall(r'(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+',text)
    base = int(raw[0][0],16)
    return base,{int(at,16)-base:word for at,word in raw}

def target(d, site, base):
    return int(d[site][1].split('<')[0].strip().rsplit(' ',1)[-1],16)-base

def member_loop(case, version, role, out):
    scalar = role=='B'
    if scalar:
        obj=Path(version+'-probe-objects',case,'entry.o')
    else:
        obj=Path(version+'-qualified',case,'original/entry.o')
    text=disassemble(obj)
    (out/(role+'.asm')).write_text(text)
    d=decode(text)
    base,w=words(text)
    candidates=[]
    for a,c,_ in loops(d):
        if not 20 <= (c-a)//4+1 <= 55:
            continue
        ops=Counter(d[pc][0] for pc in range(a,c+4,4))
        if ops['fdiv.2d']==1 and ops['uzp1.2d']==0:
            candidates.append((a,c,ops))
    [(a,c,ops)]=candidates
    reached=range(a,c+4,4)
    loads=[d[pc][1] for pc in reached if d[pc][0]=='ldr']
    assert len(loads)==3 and all(op.startswith('d') for op in loads)
    assert all('[sp' not in d[pc][1] for pc in reached)
    assert not any(op.startswith(('fmadd','fmla','fms')) for op in ops)
    assert ops['dup.2d']==3
    guard_ops=('fcmp','fccmp','b.eq') if scalar else ('fcmeq.2d','umaxp.4s','mov.d','cbnz')
    assert all(ops[op]==1 for op in guard_ops)
    if scalar:
        assert not any(ops[op] for op in ('fcmeq.2d','umaxp.4s','mov.d','cbnz'))
    if scalar:
        first = next(pc for pc in reached if d[pc][0]=='fcmp')
        assert [d[pc][0] for pc in range(first, first+12, 4)] == list(guard_ops)
        assert d[first+4][1].endswith('ne') and '#0x4' in d[first+4][1]
    count=dict(head=a,backedge=c,size=len(reached),neighbor_loads=len(loads),neighbor_bytes=8*len(loads),
               stack_operands=0,object_sha256=digest(obj),arithmetic=ops,guard=guard_ops)
    branches=[pc for pc in reached if d[pc][0]==('b.eq' if scalar else 'cbnz')]
    assert len(branches)==1
    [cold]=set(target(d,site,base) for site in branches)
    latch_exit=c+4
    exits={a,latch_exit}
    if d[latch_exit][0]=='b':
        exits.add(target(d,latch_exit,base))
    frontier=[cold]
    visited=set()
    while frontier:
        pc=frontier.pop()
        if pc in exits or pc in visited:
            continue
        visited.add(pc)
        op,args=d[pc]
        assert not op.startswith(('ld','st','ret','bl')) and len(visited)<115
        if op=='b':
            frontier.append(target(d,pc,base))
        else:
            if op.startswith('b.') or op in ('cbz','cbnz','tbz','tbnz'):
                frontier.append(target(d,pc,base))
            frontier.append(pc+4)
    count.update(mixed_member_start=cold,mixed_member_instructions=sorted(visited))
    if timed:
        plan=read(Path(trial+'-matched/plan.json'))
        _, size=case.split('/')
        place=read(Path(trial+'-placement-'+size,'plan.json'))
        actors={lane+'/primary':plan['actors'][lane][case][role] for lane in ('entry','whole')}
        actors.update({lane:pair[role] for lane,pair in place['actors'].items()})
        relinks={}
        for name,actor in actors.items():
            binary=Path(actor['path'])/actor['binary']
            assert digest(binary)==actor['binary_sha256']
            assert digest(binary.parent/'entry.o')==count['object_sha256']
            addr,linked=words(disassemble(binary))
            pcs=range(a,c+4,4)
            assert [linked[pc] for pc in pcs]==[w[pc] for pc in pcs]
            assert all(linked[pc]==w[pc] for pc in visited)
            assert addr==actor['entry_address']
            relinks[name]=dict(entry=addr,body=addr+a)
        count['linked']=relinks
    return count

def work(case):
    d=read(Path('cases',case,'typed-fixture.json'))['inputs']
    occupancy=d['counts']['values']
    xyz=[d[key]['values'] for key in ('xs','ys','zs')]
    width=round(len(occupancy)**(1/3))
    stride=len(xyz[0])//len(occupancy)
    assert width**3==len(occupancy)
    assert all(len(bank)==stride*len(occupancy) for bank in xyz)
    assert 0<min(occupancy) and max(occupancy)<=stride
    cells={loc:range(k*stride,k*stride+n) for k,(loc,n) in enumerate(
        zip(product(range(width),repeat=3),occupancy,strict=True))}
    visited=paired=members=exceptions=0
    for loc,points in cells.items():
        choices=product(*(range(max(i-1,0),min(i+2,width)) for i in loc))
        spans=[cells[q] for q in choices]
        assert len(spans)>1
        terms=sum(map(len,spans))
        visited+=terms*len(points)
        pairs=list(zip(points[::2],points[1::2]))
        paired+=len(pairs)
        members+=terms*len(pairs)
        for a,c in pairs:
            exceptions+=sum(xyz[0][a]==xyz[0][q] or xyz[0][c]==xyz[0][q] for span in spans for q in span)
    assert members and exceptions< members
    return dict(origin_pairs=paired,shared_members=members,mixed_members=exceptions,
                original_member_visits=visited,independent_member_visits=visited-2*members,
                original_neighbor_bytes=visited*24,modeled_neighbor_bytes=(visited-members)*24,
                removed_coordinate_words=3*members)

changes=read(Path(trial+'-probe-objects/results.json'))
assert len(changes)==30
scope={k for k,v in changes.items() if v['changed']}
assert scope=={'md-grid/'+s for s in ('small','stock','large')}
out={}
for case in sorted(scope):
    folder=Path(trial+'-proof',case)
    folder.mkdir(parents=True,exist_ok=True)
    before=member_loop(case,parent,'A',folder)
    after=member_loop(case,trial,'B',folder)
    if timed:
        assert all(before['linked'][k]['entry']==v['entry'] for k,v in after['linked'].items())
    detail=work(case)
    assert before['size']==34
    assert all(after['arithmetic'][op]==before['arithmetic'][op] for op in ('fadd.2d','fsub.2d','fmul.2d','fdiv.2d'))
    assert after['neighbor_bytes']==before['neighbor_bytes']==24
    out[case]=dict(before=before,after=after,work=detail)
    print(case,before['size'],after['size'],before['guard'],after['guard'],flush=True)
write(Path(trial+'-proof/results.json'),out)
