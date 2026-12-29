"""Measure the instruction path from an active origin through a successful cache lookup."""
from pathlib import Path
from attribute_window import decode
from audit_shared_right_lane_products import disassemble,machine_words
from count_miss_intervals import trace,target
from count_schedule_admission import inspect
from recover_workers import read,write,digest
from collections import Counter
import sys
def active_hit(code,case):
    t=trace(code,case)
    origin=inspect(code,case)['origin_loop'][0]
    i=origin
    path=[]
    # For an active, in-range origin on a hit all initial exit, table,
    # and unused-slot branches fall through. Descriptor/start and each
    # fixed read take their validated edge. The cache hit skips the build.
    expected=['b.hi','b.eq','b.hs','b.hs','cbnz','b.lo','b.lo','b.lo','cbz','b']
    if not any(code[i][0]=='b.lo' for i in range(origin,t['hit_test'],4)): expected=[x for x in expected if x!='b.lo']
    branches=[]
    while i!=t['ready']:
        assert origin<=i<t['miss'] and i not in path
        op,args=code[i];path.append(i)
        taken=False
        if op.startswith('b.') or op in ('b','cbz','cbnz','tbz','tbnz'):
            assert op==expected[len(branches)], (hex(i),op,args)
            if op=='cbz':assert i==t['hit_test']
            branches.append(op)
            taken=op in ('cbnz','b.lo','b')
        i=target(args) if taken else i+4
    assert branches==expected
    assert len(set(path)&set(t['picks']))==(0 if t['on_miss'] else 6)
    stack=[code[p] for p in path if '[sp' in code[p][1]]
    assert all(op in ('ldr','str','ldur','stur') for op,a in stack),stack
    return dict(steps=path,instructions=len(path),stack_ops=len(stack),stack_bytes=sum({'x':8,'q':16,'w':4,'d':8}[a[0]] for op,a in stack),hits=t['starts']-t['builds'])
if __name__=='__main__':
    stem=sys.argv[1]
    proof=Path(stem+'-proof');facts=read(proof/'emitted.json')
    orig=read(Path(stem+'-matched/plan.json'))['actors']
    report={}
    for case,item in facts.items():
        rec={}
        for role in 'AB':
            path=proof/(case.replace('/','-')+'-'+role+'.asm')
            asm=path.read_text()
            _,raw=machine_words(asm)
            hit=active_hit(decode(asm),case)
            for lane in ('whole','entry'):
                actor=orig[lane][case][role];binary=Path(actor['path'])/actor['binary']
                assert digest(binary)==actor['binary_sha256']
                _,timed=machine_words(disassemble(binary))
                assert all(raw[p]==timed[p] for p in hit['steps'])
            rec[role]={**hit,'reloads':item[role]['pointer_reads']}
        a,b=rec['A'],rec['B'];n=a['hits']
        print(case,n,[(c['instructions'],c['stack_ops'],c['stack_bytes'])for c in (a,b)],'saved instructions on hits',n*(a['instructions']-b['instructions']),'saved stack bytes on hits',n*(a['stack_bytes']-b['stack_bytes']),'added pair reload bytes',8*(b['reloads']-a['reloads']))
        report[case]=rec
    write(proof/'active-hits.json',report)
