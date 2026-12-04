"""Count the ordered prefix bodies reached by the exact qualified Objects."""
from collections import Counter
import re
from common import *
from importlib.util import spec_from_file_location, module_from_spec

spec=spec_from_file_location("loop_inspection", HERE/"inspect-loop.py")
mod=module_from_spec(spec)
spec.loader.exec_module(mod)
api=mod.api
arms=dict(zip("AB",map(read,(BASE,HERE/'qualified/arm/arm.json'))))


def signature(arm, name, form):
    item=arm["inventory"]["cases"][name][form]
    whole=arm["boundary_workers"]["cases"][name][form]["whole"]
    assert sha(whole["argv"][0])==whole["sha256"]
    return [sha(valid(item["object"])),sha(valid(item["worker"])),whole["sha256"]]


def vector_loads(body):
    return sum((2 if op['op']=='ldp' else 1) for op in body
               if op['op'] in ('ldr','ldur','ldp') and op['args'].startswith('q'))


def body_contains_one_pair(body):
    ops=Counter(x['op'] for x in body)
    return (vector_loads(body)==5 and ops['fmul.2d']==ops['fadd.2d']==4
            and ops['uzp1.2d']==ops['uzp2.2d']==2)


def two_pair_body(obj, phase):
    try:
        _,(at,end,body)=mod.identify(obj.parent,2)
    except AssertionError:
        pass
    else:
        return [(at,end,body,2)]
    symbol=phase['symbol']
    start=api['MACH']['symbol'](HERE,str(obj),symbol)
    code=api['disassemble'](obj)
    bodies=[]
    for pc,inst in code.items():
        if not start<=pc<start+phase['code_bytes'] or inst['op']!='cbnz':
            continue
        forward=re.search(r'0x([0-9a-f]+).*<_' + symbol,inst['args'])
        if not forward or pc>=int(forward[1],16):
            continue
        first=int(forward[1],16)
        end=next((i for i in range(first,first+24*4,4) if code[i]['op']=='b'),None)
        if end is None:
            continue
        backward=re.search(r'0x([0-9a-f]+).*<_' + symbol,code[end]['args'])
        if not backward:
            continue
        second=int(backward[1],16)
        if not start<=second<pc<first<=end<start+phase['code_bytes']:
            continue
        low={i:code[i] for i in range(first,end+4,4)}
        high={i:code[i] for i in range(second,pc+4,4)}
        if body_contains_one_pair(low.values()) and body_contains_one_pair(high.values()):
            bodies.append([(first,end,low,1),(second,pc,high,1)])
    assert len(bodies)==1,obj
    return bodies[0]


case="cholesky"
protected={}
for name in ('bicg','mvt','durbin'):
    protected[name]={}
    for form in ('original','decoded'):
        a,b=(signature(arm,name,form) for arm in arms.values())
        assert a==b,(name,form,a,b)
        protected[name][form]=a

out={}
for role,arm in arms.items():
    out[role]={}
    for form,ref in arm['inventory']['cases'][case].items():
        obj=valid(ref['object'])
        (phase,)=read(valid(ref['metadata']))['numeric_phases']
        symbol=phase['symbol']
        if role=='A':
            usable,(at,end,body)=mod.identify(obj.parent,1)
            layouts=[(at,end,body,1)]
        else:
            layouts=two_pair_body(obj,phase)
        probe=HERE/'census'/role/form
        sites={pc: f"term-pairs-{j}" for j,(pc,_,_,_) in enumerate(layouts)}
        receipt=api['run_counts'](obj.parent,probe,symbol,sites)
        hits={x['object_offset']:x['hits_per_call'] for x in receipt['sites']}
        counts=Counter()
        report=[]
        for at,end,body,pairs in layouts:
            hits_here=hits[at]
            assert hits_here>0
            counts['term_pairs']+=hits_here*pairs
            counts['prefix_body_instructions']+=hits_here*len(body)
            for x in body.values():
                counts[x['op']]+=hits_here
            report.append(dict(offset=at,end=end,executions=hits_here,pairs_per_execution=pairs,
                               body=[dict(offset=pc,**op) for pc,op in body.items()]))
        out[role][form]={
            'object_sha256': sha(obj), 'phase_code_bytes': phase['code_bytes'],
            'phase_stack_bytes': phase['stack_bytes'], 'counts': counts, 'bodies': report,
            'count_receipt_sha256': sha(probe/'counts.json'),
        }
        print(role,form,dict(counts),flush=True)
for form in ('original','decoded'):
    a,b=(out[role][form]['counts'] for role in 'AB')
    for op in ('term_pairs','fmul.2d','fadd.2d','ldr','uzp1.2d','uzp2.2d'):
        assert a[op]==b[op],(form,op,a[op],b[op])
    assert b['prefix_body_instructions'] < a['prefix_body_instructions'],(form,a,b)
write(HERE/'cholesky-prefix-pair-groups-physical.json',{
    'eligible_for_timing': True, 'old_and_candidate_forms': out,
    'protected_original_and_decoded_workers': protected,
    'edge_qualification_sha256': sha(HERE/'edge/qualification.json'),
    'source_patch_sha256': sha(HERE/'source.patch'),
})
