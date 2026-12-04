"""Verify the reached stack argument traffic at the ordinary arithmetic call."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import re
from runpy import run_path
from common import *

native=run_path(str(HERE/'count-native.py'))
roots={'A':BASE.parent.parent/'entry','B':HERE/'candidate/entry'}
BODY='mech_compact_f64_products'
ENTRY='mech_compact_closed_v2'


def argument_offsets(ops, first, last, opcodes, base):
    offsets={}
    for pc in range(first,last,4):
        inst=ops[pc]
        match=re.fullmatch(r'(x\d+), \['+base+r'(?:, #(\d+))?\]',inst['args'])
        if inst['op'] in opcodes and match:
            offsets[pc]=int(match[2] or 0)
    return offsets


def measure(job):
    role,form=job
    folder=roots[role]/'2mm'/form
    obj=folder/'entry.o'
    entry=read(folder/'entry.metadata.json')['automatic_matrix_storage']
    start=native['MACH']['symbol'](HERE,obj,BODY)
    wrapper=native['MACH']['symbol'](HERE,obj,ENTRY)
    relocations=subprocess.check_output(['xcrun','llvm-objdump','-r',obj],text=True)
    enters=[int(pc,16) for pc in re.findall(r'(?m)^([0-9a-f]+)\s+ARM64_RELOC_BRANCH26\s+_mech_compact_f64_products$',relocations)]
    call,=[pc for pc in enters if wrapper<=pc<wrapper+entry['ordinary_entry']['code_bytes']]
    ops=native['disassemble'](obj)
    first=next(pc for pc in range(start,start+120,4) if ops[pc]['op']=='cmp')
    if role=='A':
        materialize,= [pc for pc in range(call-160,call,4) if ops[pc]['op']=='add' and re.fullmatch(r'x0, sp, #\d+',ops[pc]['args'])]
        packet_offset=int(ops[materialize]['args'].split('#')[1])
        stores=argument_offsets(ops,materialize,call,('str','stur'),'sp')
        assert list(stores.values())==list(range(packet_offset,packet_offset+96,8))
        loads=argument_offsets(ops,start,first,('ldr','ldur'),'x0')
        assert list(loads.values())==[0,8,16,24,32,40,56,64,80,88]
    else:
        stores=argument_offsets(ops,call-44,call,('str','stur'),'sp')
        assert list(stores.values())==[0]
        loads=argument_offsets(ops,start,first,('ldr','ldur'),'sp')
        assert list(loads.values())==[entry['arithmetic']['stack_bytes']]
    sites={pc:(ENTRY,'argument stores') for pc in stores}
    sites.update({pc:(BODY,'argument loads') for pc in loads})
    for pc,inst in ops.items():
        if not start<=pc<start+entry['arithmetic']['code_bytes']:
            continue
        if inst['op'] in ('fmul.2d','fadd.2d','ld1r.2d'):
            sites[pc]=(BODY,inst['op'])
    out=HERE/'census'/role/form
    trace=native['run_counts'](folder,out,sites)
    counts=Counter()
    for row in trace['sites']:
        counts[row['group']]+=row['hits_per_call']
    assert counts['argument stores']==len(stores) and counts['argument loads']==len(loads)
    return {'object': sha(obj),'trace':sha(out/'counts.json'),'liveout':trace['full_output_sha256'],
            'arithmetic':entry['arithmetic'],'ordinary_entry':entry['ordinary_entry'],
            'direct_entry':entry['direct_entry'],'counts':dict(counts),'stores':stores,'loads':loads}


jobs=[(role,form) for form in ('original','decoded') for role in roots]
with ThreadPoolExecutor(max_workers=2) as pool:
    results=dict(zip(jobs,pool.map(measure,jobs),strict=True))
for form in ('original','decoded'):
    a,b=(results[role,form] for role in 'AB')
    assert a['liveout']==b['liveout']
    for op in ('fmul.2d','fadd.2d','ld1r.2d'):
        assert a['counts'][op]==b['counts'][op]
    print(form,a['counts'],b['counts'],flush=True)
write(HERE/'physical-work.json',{role:{form:results[role,form] for form in ('original','decoded')} for role in roots})
